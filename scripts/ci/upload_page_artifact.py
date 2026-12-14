#!/usr/bin/env python3
"""Upload a complete static site through authenticated, digest-bound per-file requests with retries."""

import argparse
import concurrent.futures
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import sys
import threading
import time
import unicodedata
from urllib.parse import urlsplit

ATTEMPTS = 9
SESSION_ATTEMPTS = 3
SLUG_PATTERN = r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?"
MAX_FILE_BYTES = 16 * 1024 * 1024
MAX_FILE_COUNT = 8192
MAX_TOTAL_BYTES = 512 * 1024 * 1024
MAX_PATH_BYTES = 4096
MAX_PATH_DEPTH = 128
INDEX_FILE = "index.html"
EXCLUDED_PARTS = {".DS_Store", ".git", ".deploy"}
FILE_DIGEST_HEADER = "X-File-SHA256"
UPLOAD_BYTES_PER_SECOND = 4 * 1024
MIN_REQUEST_TIMEOUT = 120
MAX_REQUEST_TIMEOUT = 3600
UPLOAD_WORKERS = 6


class UploadError(Exception):
    """A failed upload that must not be reported as a successful deployment."""


def sha256_bytes(payload):
    return hashlib.sha256(payload).hexdigest()


def sha256_file(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def request_timeout(payload_size):
    """Scale the socket timeout to the announced size of the request body."""
    if not payload_size:
        return MIN_REQUEST_TIMEOUT
    needed = payload_size // UPLOAD_BYTES_PER_SECOND
    return max(MIN_REQUEST_TIMEOUT, min(MAX_REQUEST_TIMEOUT, needed))


def request_json(base_url, method, path, key=None, body=None, content_type=None, extra=None):
    """Require HTTP 2xx and the server's successful JSON envelope; never follow redirects."""
    parsed = urlsplit(base_url)
    headers = {"Accept": "application/json"}
    if key:
        headers["Authorization"] = "Bearer " + key
    if content_type:
        headers["Content-Type"] = content_type
    headers.update(extra or {})
    timeout = request_timeout(len(body) if body else 0)
    for attempt in range(ATTEMPTS):
        if attempt:
            time.sleep(min(30, 2 ** (attempt - 1)))
        connection_type = (
            http.client.HTTPSConnection
            if parsed.scheme == "https"
            else http.client.HTTPConnection
        )
        connection = connection_type(parsed.hostname, parsed.port, timeout=timeout)
        status = None
        try:
            connection.request(method, parsed.path.rstrip("/") + path, body=body, headers=headers)
            response = connection.getresponse()
            status = response.status
            raw = response.read(1024 * 1024 + 1)
            if 200 <= status < 300:
                if len(raw) > 1024 * 1024:
                    raise UploadError("API response exceeds the permitted size")
                try:
                    envelope = json.loads(raw)
                except (ValueError, UnicodeDecodeError) as error:
                    raise UploadError("API returned non-JSON success content") from error
                if not isinstance(envelope, dict) or "data" not in envelope:
                    raise UploadError("API returned an invalid success envelope")
                if "success" not in envelope and "statusCode" not in envelope:
                    raise UploadError("API returned an unconfirmed success envelope")
                if "success" in envelope and envelope["success"] is not True:
                    raise UploadError("API returned a failed business envelope")
                if "statusCode" in envelope and envelope["statusCode"] != 200:
                    raise UploadError("API returned a failed legacy envelope")
                return envelope["data"]
            if status in (400, 401, 403, 413, 422):
                raise UploadError(f"{method} request rejected permanently (HTTP {status})")
        except (OSError, http.client.HTTPException):
            pass
        finally:
            connection.close()
        print(
            f"{method} request failed (HTTP {status or 'transport error'}, attempt {attempt + 1}/{ATTEMPTS})",
            file=sys.stderr,
            flush=True,
        )
    raise UploadError("Request failed after the initial attempt and retries")


def safe_relative_path(relative):
    """Mirror the server's path rules so an unsafe tree is refused before any request."""
    if (
        not relative
        or len(relative.encode("utf-8")) > MAX_PATH_BYTES
        or relative.startswith("/")
        or "\\" in relative
        or ":" in relative
        or any(unicodedata.category(character) == "Cc" for character in relative)
    ):
        raise UploadError("The site contains an unsafe file path")
    parts = relative.split("/")
    if len(parts) > MAX_PATH_DEPTH or any(part in {"", ".", ".."} for part in parts):
        raise UploadError("The site contains an unsafe file path")


def validate_base_url(base_url):
    parsed = urlsplit(base_url)
    if (
        parsed.scheme not in {"http", "https"}
        or not parsed.hostname
        or parsed.username
        or parsed.password
        or parsed.query
        or parsed.fragment
    ):
        raise UploadError("The API base URL must not contain credentials, a query or a fragment")
    if parsed.scheme != "https" and parsed.hostname not in {"127.0.0.1", "localhost", "::1"}:
        raise UploadError("Non-loopback uploads require HTTPS")


def build_manifest(directory):
    if not directory.is_dir() or not (directory / INDEX_FILE).is_file():
        raise UploadError("Site directory is missing index.html")
    entries = []
    total_bytes = 0
    for path in sorted(directory.rglob("*")):
        relative = path.relative_to(directory).as_posix()
        parts = relative.split("/")
        if any(part in EXCLUDED_PARTS for part in parts):
            continue
        if path.is_symlink():
            raise UploadError("The site contains a symbolic link")
        if not path.is_file():
            continue
        safe_relative_path(relative)
        size = path.stat().st_size
        if size > MAX_FILE_BYTES:
            raise UploadError(f"File exceeds per-file limit ({size} bytes): {relative}")
        total_bytes += size
        if len(entries) >= MAX_FILE_COUNT or total_bytes > MAX_TOTAL_BYTES:
            raise UploadError("The site exceeds the permitted file or byte budget")
        entries.append({"path": relative, "bytes": size, "sha256": sha256_file(path)})
    if not any(entry["path"] == INDEX_FILE for entry in entries):
        raise UploadError("Site manifest is missing index.html")
    return entries


def encode_manifest(entries):
    return "".join(
        f"{entry['path']}\t{entry['bytes']}\t{entry['sha256']}\n" for entry in entries
    ).encode("utf-8")


def encode_manifest_request(entries):
    return json.dumps({"files": entries}, separators=(",", ":")).encode("utf-8")


def upload_one_file(base_url, key, prefix, upload_id, index, entry, directory):
    payload = (directory / entry["path"]).read_bytes()
    if len(payload) != entry["bytes"] or sha256_bytes(payload) != entry["sha256"]:
        raise UploadError("A site file changed while uploading")
    receipt = request_json(
        base_url,
        "PUT",
        f"{prefix}/uploads/{upload_id}/files/{index}",
        key,
        payload,
        "application/octet-stream",
        {FILE_DIGEST_HEADER: entry["sha256"]},
    )
    if (
        not isinstance(receipt, dict)
        or receipt.get("index") != index
        or receipt.get("path") != entry["path"]
        or receipt.get("bytes") != entry["bytes"]
        or receipt.get("sha256") != entry["sha256"]
    ):
        raise UploadError("File receipt did not match the uploaded file")


def upload_files(base_url, key, prefix, upload_id, entries, directory, workers=UPLOAD_WORKERS):
    completed = 0
    print_lock = threading.Lock()
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        futures = {
            pool.submit(
                upload_one_file, base_url, key, prefix, upload_id, index, entry, directory
            ): entry
            for index, entry in enumerate(entries)
        }
        for future in concurrent.futures.as_completed(futures):
            future.result()
            with print_lock:
                completed += 1
                print(
                    f"Uploaded file {completed}/{len(entries)}: {futures[future]['path']}",
                    flush=True,
                )


def upload_once(directory, org, repo, base_url, key):
    qualifier = org + "/" + repo
    prefix = "/api/page-artifacts/" + qualifier
    entries = build_manifest(directory)
    manifest = encode_manifest(entries)
    manifest_sha256 = sha256_bytes(manifest)
    total_bytes = sum(entry["bytes"] for entry in entries)

    session = request_json(
        base_url,
        "POST",
        prefix + "/uploads",
        key,
        encode_manifest_request(entries),
        "application/json",
    )
    if not isinstance(session, dict):
        raise UploadError("Invalid upload session payload")
    upload_id = session.get("uploadId")
    file_count = session.get("fileCount")
    announced = session.get("manifestSha256")
    if not isinstance(upload_id, str) or not re.fullmatch(r"[A-Za-z0-9-]+", upload_id):
        raise UploadError("Invalid upload session identifier")
    if type(file_count) is not int or file_count != len(entries):
        raise UploadError("Upload session file count does not match the announced manifest")
    if announced != manifest_sha256:
        raise UploadError("Upload session manifest digest does not match the announced manifest")

    upload_files(base_url, key, prefix, upload_id, entries, directory)

    receipt = request_json(base_url, "POST", f"{prefix}/uploads/{upload_id}/commit", key, b"")
    if not isinstance(receipt, dict):
        raise UploadError("Invalid commit receipt")
    expected_receipt = {
        "name": qualifier,
        "org": org,
        "repo": repo,
        "fileCount": len(entries),
        "totalBytes": total_bytes,
        "sha256": manifest_sha256,
    }
    if any(receipt.get(field) != value for field, value in expected_receipt.items()):
        raise UploadError("Commit receipt does not match the uploaded artifact")

    catalog = request_json(base_url, "GET", "/api/page-artifacts")
    if not isinstance(catalog, dict) or not isinstance(catalog.get("artifacts"), list):
        raise UploadError("Invalid catalog after commit")
    matches = [
        item
        for item in catalog["artifacts"]
        if isinstance(item, dict)
        and item.get("name") == qualifier
        and item.get("org") == org
        and item.get("repo") == repo
    ]
    if len(matches) != 1:
        raise UploadError("Published catalog does not contain exactly one matching artifact")
    published = matches[0]
    if (
        published.get("sha256") != manifest_sha256
        or type(published.get("fileCount")) is not int
        or published["fileCount"] != len(entries)
        or type(published.get("totalBytes")) is not int
        or published["totalBytes"] != total_bytes
    ):
        raise UploadError("Published catalog does not match the uploaded artifact")
    result = dict(expected_receipt, url=base_url.rstrip("/") + "/pages/" + qualifier + "/")
    print(json.dumps(result, sort_keys=True), flush=True)
    return result


def upload(directory, org, repo, base_url, key):
    if not re.fullmatch(SLUG_PATTERN, org) or not re.fullmatch(SLUG_PATTERN, repo):
        raise UploadError("Invalid organization or repository name")
    validate_base_url(base_url)
    if not key or "\r" in key or "\n" in key:
        raise UploadError("PAGE_ARTIFACT_API_KEY is missing or invalid")
    last_error = None
    for session_try in range(SESSION_ATTEMPTS):
        if session_try:
            delay = min(30, 5 * session_try)
            print(
                f"Retrying full page-artifact upload session ({session_try + 1}/{SESSION_ATTEMPTS}) after {delay}s...",
                file=sys.stderr,
                flush=True,
            )
            time.sleep(delay)
        try:
            return upload_once(directory, org, repo, base_url, key)
        except (UploadError, OSError) as error:
            last_error = error
            if isinstance(error, UploadError) and "rejected permanently" in str(error):
                raise
    raise last_error


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--org", required=True, help="artifact organization slug")
    parser.add_argument("--repo", required=True, help="artifact repository slug")
    parser.add_argument("--base-url", default="https://devhub.vip")
    args = parser.parse_args()
    try:
        upload(
            args.directory.resolve(),
            args.org,
            args.repo,
            args.base_url,
            os.environ.get("PAGE_ARTIFACT_API_KEY", ""),
        )
    except (UploadError, OSError) as error:
        message = str(error) if isinstance(error, UploadError) else type(error).__name__
        print("Upload failed: " + message, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
