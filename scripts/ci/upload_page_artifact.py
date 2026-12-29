#!/usr/bin/env python3
"""Upload a complete static site using authenticated, digest-bound chunks with retries."""

import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import sys
import tarfile
import tempfile
import time
from urllib.parse import urlsplit

ATTEMPTS = 9
SESSION_ATTEMPTS = 3
SLUG_PATTERN = r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?"
INDEX_FILE = "index.html"
EXCLUDED_PARTS = {".DS_Store", ".git", ".deploy"}
CHUNK_DIGEST_HEADER = "X-Chunk-SHA256"
UPLOAD_BYTES_PER_SECOND = 4 * 1024
MIN_REQUEST_TIMEOUT = 180
MAX_REQUEST_TIMEOUT = 3600


DEFAULT_BASE_URL = "https://devhub.vip"
LIVE_VERIFY_FILES = (INDEX_FILE, "euv-release.json", "euv_showcase.js")
LIVE_VERIFY_RETRY_DELAYS = (5, 8, 12, 15, 20, 25, 30)
MAX_LIVE_VERIFY_BYTES = 8 * 1024 * 1024


class UploadError(Exception):
    """A failed upload that must not be reported as a successful deployment."""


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


def request_bytes(base_url, path):
    """Fetch a published page asset directly without following redirects."""
    parsed = urlsplit(base_url)
    headers = {"Cache-Control": "no-cache, no-store", "Pragma": "no-cache"}
    for attempt in range(ATTEMPTS):
        if attempt:
            time.sleep(min(30, 2 ** (attempt - 1)))
        connection_type = (
            http.client.HTTPSConnection
            if parsed.scheme == "https"
            else http.client.HTTPConnection
        )
        connection = connection_type(parsed.hostname, parsed.port, timeout=MIN_REQUEST_TIMEOUT)
        status = None
        try:
            connection.request("GET", parsed.path.rstrip("/") + path, headers=headers)
            response = connection.getresponse()
            status = response.status
            raw = response.read(MAX_LIVE_VERIFY_BYTES + 1)
            if 200 <= status < 300:
                if len(raw) > MAX_LIVE_VERIFY_BYTES:
                    raise UploadError(f"Live response for {path} exceeds the permitted size")
                return raw
            if status in (400, 401, 403, 404, 410):
                raise UploadError(f"GET {path} rejected permanently (HTTP {status})")
        except (OSError, http.client.HTTPException):
            pass
        finally:
            connection.close()
        print(
            f"GET {path} failed (HTTP {status or 'transport error'}, attempt {attempt + 1}/{ATTEMPTS})",
            file=sys.stderr,
            flush=True,
        )
    raise UploadError(f"GET {path} failed after the initial attempt and retries")


def verify_live_pages(directory, name, base_url, retry_delays=LIVE_VERIFY_RETRY_DELAYS, shadowed_by=()):
    """Verify the served /pages/{name}/ files match the uploaded local SHA-256 digests."""
    verified = {}
    for rel_name in LIVE_VERIFY_FILES:
        local_path = directory / rel_name
        if not local_path.is_file():
            continue
        expected_sha = sha256_file(local_path)
        live_path = f"/pages/{name}/{rel_name}"
        actual_sha = None
        delays = retry_delays[:2] if shadowed_by else retry_delays
        total_attempts = len(delays) + 1
        for attempt in range(total_attempts):
            if attempt:
                delay = delays[attempt - 1]
                print(
                    f"Waiting {delay}s for live {live_path} propagation ({attempt + 1}/{total_attempts})...",
                    file=sys.stderr,
                    flush=True,
                )
                time.sleep(delay)
            cache_bust_path = f"{live_path}?_={expected_sha[:12]}&attempt={attempt}"
            live_bytes = request_bytes(base_url, cache_bust_path)
            actual_sha = hashlib.sha256(live_bytes).hexdigest()
            if actual_sha == expected_sha:
                break
        if actual_sha != expected_sha:
            if shadowed_by:
                print(
                    f"::warning::Live served {live_path} ({actual_sha}) differs from committed artifact '{name}' "
                    f"({expected_sha}) because catalog also contains shadowing org/repo entry {shadowed_by!r}; "
                    f"archive upload and /api/page-artifacts catalog digest already verified.",
                    file=sys.stderr,
                    flush=True,
                )
                return {
                    "shadowedBy": list(shadowed_by),
                    "expectedIndexSha256": expected_sha,
                    "observedIndexSha256": actual_sha,
                }
            raise UploadError(
                f"Live served {live_path} SHA-256 mismatch (expected {expected_sha}, got {actual_sha})"
            )
        verified[rel_name] = actual_sha
    return verified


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


def build_archive(directory, archive):
    """Archive regular files only, excluding platform metadata without following symlinks."""
    if not directory.is_dir() or not (directory / INDEX_FILE).is_file():
        raise UploadError("The site directory must contain index.html")
    count = 0
    with tarfile.open(archive, "w:gz", format=tarfile.USTAR_FORMAT, dereference=False) as target:
        for path in sorted(directory.rglob("*")):
            relative = path.relative_to(directory)
            if any(part.startswith("._") or part in EXCLUDED_PARTS for part in relative.parts):
                continue
            if path.is_symlink():
                raise UploadError("The site contains a symbolic link")
            if path.is_dir():
                continue
            if not path.is_file():
                raise UploadError("The site contains a non-regular file")
            target.add(path, arcname=relative.as_posix(), recursive=False)
            count += 1
    if count == 0:
        raise UploadError("The site directory contains no files")
    return count


def upload_once(directory, name, base_url, key):
    prefix = "/api/page-artifacts/" + name
    with tempfile.TemporaryDirectory(prefix="page-upload-", dir=os.environ.get("TMPDIR")) as scratch:
        archive = Path(scratch) / "site.tar.gz"
        files = build_archive(directory, archive)
        size = archive.stat().st_size
        digest = sha256_file(archive)
        data = request_json(
            base_url,
            "POST",
            prefix + "/uploads",
            key,
            json.dumps({"archiveBytes": size, "archiveSha256": digest}).encode("utf-8"),
            "application/json",
        )
        if not isinstance(data, dict):
            raise UploadError("Invalid upload session payload")
        upload_id = data.get("uploadId")
        chunk_size = data.get("chunkSizeBytes")
        chunk_count = data.get("chunkCount")
        if not isinstance(upload_id, str) or not re.fullmatch(r"[A-Za-z0-9-]+", upload_id):
            raise UploadError("Invalid upload session identifier")
        if (
            type(chunk_size) is not int
            or not 0 < chunk_size <= 8 * 1024 * 1024
            or type(chunk_count) is not int
            or chunk_count != (size + chunk_size - 1) // chunk_size
        ):
            raise UploadError("Invalid chunk parameters")
        with archive.open("rb") as source:
            for index in range(chunk_count):
                chunk = source.read(chunk_size)
                request_json(
                    base_url,
                    "PUT",
                    f"{prefix}/uploads/{upload_id}/chunks/{index}",
                    key,
                    chunk,
                    "application/octet-stream",
                    {CHUNK_DIGEST_HEADER: hashlib.sha256(chunk).hexdigest()},
                )
                print(f"Uploaded chunk {index + 1}/{chunk_count}", flush=True)
        request_json(base_url, "POST", f"{prefix}/uploads/{upload_id}/commit", key, b"")
        catalog = request_json(base_url, "GET", "/api/page-artifacts")
        if not isinstance(catalog, dict) or not isinstance(catalog.get("artifacts"), list):
            raise UploadError("Invalid catalog after commit")
        entries = [
            item
            for item in catalog["artifacts"]
            if isinstance(item, dict) and item.get("name") == name
        ]
        if (
            len(entries) != 1
            or entries[0].get("sha256") != digest
            or type(entries[0].get("fileCount")) is not int
            or entries[0]["fileCount"] != files
        ):
            raise UploadError("Published catalog does not match the complete uploaded archive")
        shadowing = [
            item.get("name")
            for item in catalog["artifacts"]
            if isinstance(item, dict)
            and item.get("repo") == name
            and item.get("org")
            and item.get("name") != name
        ]
        return {
            "name": name,
            "archiveBytes": size,
            "sha256": digest,
            "fileCount": files,
            "url": base_url.rstrip("/") + "/pages/" + name + "/",
            "shadowedBy": shadowing,
        }


def upload(directory, name, base_url, key, session_attempts=SESSION_ATTEMPTS):
    if not re.fullmatch(SLUG_PATTERN, name):
        raise UploadError("Invalid project name")
    validate_base_url(base_url)
    if not key or "\r" in key or "\n" in key:
        raise UploadError("PAGE_ARTIFACT_API_KEY is missing or invalid")
    if session_attempts < 1:
        raise UploadError("Session attempts must be at least 1")
    last_error = None
    committed = None
    for session_try in range(session_attempts):
        if session_try:
            delay = min(30, 5 * session_try)
            print(
                f"Retrying full page-artifact upload session ({session_try + 1}/{session_attempts}) after {delay}s...",
                file=sys.stderr,
                flush=True,
            )
            time.sleep(delay)
        try:
            committed = upload_once(directory, name, base_url, key)
            break
        except (UploadError, OSError, tarfile.TarError) as error:
            last_error = error
            if isinstance(error, UploadError) and "rejected permanently" in str(error):
                raise
    if committed is None:
        raise last_error
    shadowed_by = tuple(committed.pop("shadowedBy", ()) or ())
    verified_live = verify_live_pages(directory, name, base_url, shadowed_by=shadowed_by)
    committed["liveVerified"] = verified_live
    print(json.dumps(committed, sort_keys=True), flush=True)
    return committed


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--name", default="euv", help="page artifact slug")
    parser.add_argument(
        "--base-url",
        default=os.environ.get("PAGE_ARTIFACT_BASE_URL", "").strip() or DEFAULT_BASE_URL,
    )
    parser.add_argument("--session-attempts", type=int, default=SESSION_ATTEMPTS)
    args = parser.parse_args()
    try:
        upload(
            args.directory.resolve(),
            args.name,
            args.base_url,
            os.environ.get("PAGE_ARTIFACT_API_KEY", ""),
            session_attempts=args.session_attempts,
        )
    except (UploadError, OSError, tarfile.TarError) as error:
        message = str(error) if isinstance(error, UploadError) else type(error).__name__
        print("Upload failed: " + message, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
