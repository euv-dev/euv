use super::*;

/// Queries live browser accessibility preferences (`prefers-reduced-motion`, `prefers-contrast`) via `window.matchMedia`.
///
/// # Returns
///
/// - `A11yPreferences` - Active browser accessibility preferences snapshot.
#[must_use]
pub(crate) fn web_query_a11y_preferences() -> A11yPreferences {
    let Some(win) = window() else {
        return A11yPreferences::default();
    };
    let reduced_motion: bool = win
        .match_media(WEB_REDUCED_MOTION_QUERY)
        .ok()
        .flatten()
        .map(|mql: MediaQueryList| mql.matches())
        .unwrap_or(false);
    let high_contrast: bool = win
        .match_media(WEB_HIGH_CONTRAST_QUERY)
        .ok()
        .flatten()
        .map(|mql: MediaQueryList| mql.matches())
        .unwrap_or(false);
    A11yPreferences::new(
        reduced_motion,
        high_contrast,
        false,
        A11Y_FONT_SCALE_DEFAULT,
    )
    .sanitized()
}

/// Ensures a visually hidden ARIA container element with `id` exists inside `document.body`.
///
/// # Arguments
///
/// - `&Document` - Active browser DOM document.
/// - `&str` - Target element identifier.
/// - `&str` - ARIA role attribute value.
///
/// # Returns
///
/// - `Option<Element>` - Existing or newly attached DOM element.
#[must_use]
fn web_ensure_a11y_container(doc: &Document, id: &str, role: &str) -> Option<Element> {
    if let Some(existing) = doc.get_element_by_id(id) {
        let _: Result<(), JsValue> = existing.set_attribute(WEB_ATTR_ROLE, role);
        return Some(existing);
    }
    let body: HtmlElement = doc.body()?;
    let el: Element = doc.create_element(WEB_A11Y_DIV_TAG).ok()?;
    el.set_id(id);
    let _: Result<(), JsValue> = el.set_attribute(WEB_ATTR_CLASS, WEB_A11Y_SR_ONLY_CLASS);
    let _: Result<(), JsValue> = el.set_attribute(WEB_ATTR_STYLE, WEB_A11Y_ROOT_STYLE);
    let _: Result<(), JsValue> = el.set_attribute(WEB_ATTR_ROLE, role);
    drop(body.append_child(&el));
    Some(el)
}

/// Resolves the `NodeId` tagged onto a browser ARIA mirror element or its nearest tagged ancestor.
///
/// # Arguments
///
/// - `&Element` - Event target DOM element.
///
/// # Returns
///
/// - `Option<NodeId>` - Decoded scene `NodeId` when present.
#[must_use]
fn web_a11y_node_id_from_element(el: &Element) -> Option<NodeId> {
    let mut cursor: Option<Element> = Some(el.clone());
    while let Some(cur) = cursor {
        if let Some(idx_s) = cur.get_attribute(WEB_ATTR_DATA_NODE)
            && let Ok(idx) = idx_s.parse::<u32>()
        {
            let node_gen: u32 = cur
                .get_attribute(WEB_ATTR_DATA_NODE_GEN)
                .and_then(|g: String| g.parse::<u32>().ok())
                .unwrap_or(0);
            return Some(NodeId::new(idx, node_gen));
        }
        cursor = cur.parent_element();
    }
    None
}

/// Attaches delegated `click`, `focusin`, and `keydown` listeners once on `#euv-a11y-root` so screen readers and browser automation can natively invoke EUV controls.
///
/// # Arguments
///
/// - `&Element` - `#euv-a11y-root` DOM container element.
fn web_ensure_a11y_delegated_listeners(root_el: &Element) {
    if WEB_A11Y_LISTENERS_ATTACHED.with(Cell::get) {
        return;
    }
    let click_cb: Closure<dyn FnMut(web_sys::Event)> =
        Closure::wrap(Box::new(|ev: web_sys::Event| {
            if let Some(target) = ev.target()
                && let Ok(el) = target.dyn_into::<Element>()
                && let Some(nid) = web_a11y_node_id_from_element(&el)
            {
                WEB_A11Y_ACTION_QUEUE.with(|q: &RefCell<Vec<A11yActionRequest>>| {
                    if let Ok(mut list) = q.try_borrow_mut() {
                        list.push(A11yActionRequest::new(nid, A11yAction::Click));
                    }
                });
                notify_frame_needed();
            }
        }) as Box<dyn FnMut(web_sys::Event)>);
    let focus_cb: Closure<dyn FnMut(web_sys::Event)> =
        Closure::wrap(Box::new(|ev: web_sys::Event| {
            if let Some(target) = ev.target()
                && let Ok(el) = target.dyn_into::<Element>()
                && let Some(nid) = web_a11y_node_id_from_element(&el)
            {
                WEB_A11Y_ACTION_QUEUE.with(|q: &RefCell<Vec<A11yActionRequest>>| {
                    if let Ok(mut list) = q.try_borrow_mut() {
                        list.push(A11yActionRequest::new(nid, A11yAction::Focus));
                    }
                });
                notify_frame_needed();
            }
        }) as Box<dyn FnMut(web_sys::Event)>);
    let key_cb: Closure<dyn FnMut(web_sys::KeyboardEvent)> =
        Closure::wrap(Box::new(|ev: web_sys::KeyboardEvent| {
            let key: String = ev.key();
            if key != WEB_KEY_ENTER && key != WEB_KEY_SPACE {
                return;
            }
            if let Some(target) = ev.target()
                && let Ok(el) = target.dyn_into::<Element>()
                && let Some(nid) = web_a11y_node_id_from_element(&el)
            {
                ev.prevent_default();
                WEB_A11Y_ACTION_QUEUE.with(|q: &RefCell<Vec<A11yActionRequest>>| {
                    if let Ok(mut list) = q.try_borrow_mut() {
                        list.push(A11yActionRequest::new(nid, A11yAction::Click));
                    }
                });
                notify_frame_needed();
            }
        }) as Box<dyn FnMut(web_sys::KeyboardEvent)>);
    let _: Result<(), JsValue> = root_el
        .add_event_listener_with_callback(WEB_EVENT_CLICK, click_cb.as_ref().unchecked_ref());
    let _: Result<(), JsValue> = root_el
        .add_event_listener_with_callback(WEB_EVENT_FOCUSIN, focus_cb.as_ref().unchecked_ref());
    let _: Result<(), JsValue> = root_el
        .add_event_listener_with_callback(WEB_EVENT_KEYDOWN, key_cb.as_ref().unchecked_ref());
    click_cb.forget();
    focus_cb.forget();
    key_cb.forget();
    WEB_A11Y_LISTENERS_ATTACHED.with(|flag: &Cell<bool>| flag.set(true));
}

/// Drains all queued browser ARIA mirror actions triggered by screen readers or browser automation.
///
/// # Returns
///
/// - `Vec<A11yActionRequest>` - Ordered assistive actions to execute on the EUV scene tree.
#[must_use]
pub(crate) fn web_drain_a11y_actions() -> Vec<A11yActionRequest> {
    WEB_A11Y_ACTION_QUEUE.with(|q: &RefCell<Vec<A11yActionRequest>>| {
        q.try_borrow_mut()
            .map(|mut list: RefMut<'_, Vec<A11yActionRequest>>| take(&mut *list))
            .unwrap_or_default()
    })
}

/// Sets attribute `name` to `val` only when changed, or removes it when `value` is `None`.
///
/// # Arguments
///
/// - `&Element` - Target DOM mirror element.
/// - `&str` - HTML or ARIA attribute name.
/// - `Option<&str>` - Desired attribute value or `None` to remove the attribute.
fn web_set_or_remove_attr(el: &Element, name: &str, value: Option<&str>) {
    match value {
        Some(desired) => {
            if el.get_attribute(name).as_deref() != Some(desired) {
                let _: Result<(), JsValue> = el.set_attribute(name, desired);
            }
        }
        None => {
            if el.has_attribute(name) {
                let _: Result<(), JsValue> = el.remove_attribute(name);
            }
        }
    }
}

/// Patches all semantic ARIA attributes and leaf text content on an existing DOM mirror element in place without detaching focus.
///
/// # Arguments
///
/// - `&Element` - Existing mounted DOM element.
/// - `&A11yNode` - Latest accessibility node state.
/// - `A11yDomTag` - HTML tag category of `item`.
fn web_patch_a11y_element(item: &Element, node: &A11yNode, tag: A11yDomTag) {
    let props: &A11yProps = node.get_props();
    let role: A11yRole = props.get_role();
    let is_button_like: bool = tag == A11yDomTag::Button;
    let is_input_like: bool = tag == A11yDomTag::Input;
    web_set_or_remove_attr(
        item,
        WEB_ATTR_TYPE,
        if is_button_like {
            Some(WEB_A11Y_TYPE_BUTTON)
        } else {
            None
        },
    );
    let node_idx_str: String = node.get_id().get_index().to_string();
    let node_gen_str: String = node.get_id().get_generation().to_string();
    web_set_or_remove_attr(item, WEB_ATTR_DATA_NODE, Some(&node_idx_str));
    web_set_or_remove_attr(item, WEB_ATTR_DATA_NODE_GEN, Some(&node_gen_str));
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ROLE,
        Some(role.native_role_name(PlatformKind::Web)),
    );
    let is_extra_focusable: bool = matches!(role, A11yRole::ComboBox | A11yRole::TreeItem);
    let is_focusable: bool = [is_button_like, is_input_like, is_extra_focusable]
        .into_iter()
        .any(|flag: bool| flag);
    let tabindex_val: Option<&str> = if is_focusable {
        Some(if props.get_disabled() {
            WEB_ATTR_TABINDEX_NEG_ONE
        } else {
            WEB_ATTR_TABINDEX_ZERO
        })
    } else {
        None
    };
    web_set_or_remove_attr(item, WEB_ATTR_TABINDEX, tabindex_val);
    web_set_or_remove_attr(
        item,
        WEB_ATTR_DATA_FOCUSED,
        node.get_focused().then_some(WEB_ATTR_TRUE),
    );
    let label: &str = props.get_label().as_str();
    let value: &str = props.get_value().as_str();
    let hint: &str = props.get_hint().as_str();
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_LABEL,
        (!label.is_empty()).then_some(label),
    );
    if is_input_like {
        web_set_or_remove_attr(item, WEB_ATTR_VALUE, (!value.is_empty()).then_some(value));
        web_set_or_remove_attr(item, WEB_ATTR_ARIA_VALUETEXT, None);
    } else {
        web_set_or_remove_attr(item, WEB_ATTR_VALUE, None);
        web_set_or_remove_attr(
            item,
            WEB_ATTR_ARIA_VALUETEXT,
            (!value.is_empty()).then_some(value),
        );
    }
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_DESCRIPTION,
        (!hint.is_empty()).then_some(hint),
    );
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_DISABLED,
        props.get_disabled().then_some(WEB_ATTR_TRUE),
    );
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_CHECKED,
        props.checked_state().map(|checked: bool| {
            if checked {
                WEB_ATTR_TRUE
            } else {
                WEB_ATTR_FALSE
            }
        }),
    );
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_EXPANDED,
        props.expanded_state().map(|expanded: bool| {
            if expanded {
                WEB_ATTR_TRUE
            } else {
                WEB_ATTR_FALSE
            }
        }),
    );
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_SELECTED,
        props.selected_state().map(|selected: bool| {
            if selected {
                WEB_ATTR_TRUE
            } else {
                WEB_ATTR_FALSE
            }
        }),
    );
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_MODAL,
        props.get_modal().then_some(WEB_ATTR_TRUE),
    );
    let heading_lvl: String = if props.get_heading_level() > 0 {
        props.get_heading_level().to_string()
    } else {
        String::new()
    };
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_LEVEL,
        (!heading_lvl.is_empty()).then_some(heading_lvl.as_str()),
    );
    web_set_or_remove_attr(
        item,
        WEB_ATTR_ARIA_LIVE,
        (props.get_live_region() != A11yLiveRegion::Off)
            .then_some(props.get_live_region().as_str()),
    );
    if !is_input_like && node.get_children().is_empty() {
        let desired_text: &str = if !label.is_empty() {
            label
        } else if !value.is_empty() {
            value
        } else {
            ""
        };
        if item.text_content().as_deref().unwrap_or("") != desired_text {
            item.set_text_content(Some(desired_text));
        }
    }
}

/// Reconciles `parent`'s direct DOM child sequence to match `desired_children` using `Node::is_same_node` and `insert_before` so unchanged nodes retain focus.
///
/// # Arguments
///
/// - `&Element` - Parent DOM container (`#euv-a11y-root` or a mounted container element).
/// - `&[Element]` - Desired ordered list of direct child DOM elements.
fn web_reconcile_child_order(parent: &Element, desired_children: &[Element]) {
    let mut cursor: Option<Node> = parent.first_child();
    for child_el in desired_children.iter() {
        let child_node: &Node = child_el.as_ref();
        if let Some(ref cur) = cursor
            && cur.is_same_node(Some(child_node))
        {
            cursor = cur.next_sibling();
            continue;
        }
        let _: Result<Node, JsValue> = parent.insert_before(child_node, cursor.as_ref());
    }
    while let Some(extra) = cursor {
        let next: Option<Node> = extra.next_sibling();
        let _: Result<Node, JsValue> = parent.remove_child(&extra);
        cursor = next;
    }
}

/// Synchronizes the compiled `A11yTree` snapshot incrementally into the visually hidden hierarchical `#euv-a11y-root` semantic DOM ARIA mirror.
///
/// # Arguments
///
/// - `&A11yTree` - Latest compiled accessibility tree snapshot.
/// - `&A11yTreeDiff` - Incremental delta emitted since the previous accessibility sync.
pub(crate) fn web_sync_a11y_dom(tree: &A11yTree, diff: &A11yTreeDiff) {
    let Some(win) = window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let Some(root_el) = web_ensure_a11y_container(&doc, WEB_A11Y_ROOT_ID, ROLE_ARIA_REGION) else {
        return;
    };
    web_set_or_remove_attr(&root_el, WEB_ATTR_ARIA_LABEL, Some(WEB_A11Y_ROOT_LABEL));
    web_ensure_a11y_delegated_listeners(&root_el);
    let mut initialized: bool = WEB_A11Y_INITIALIZED.with(Cell::get);
    if initialized && !root_el.has_child_nodes() {
        let has_cached: bool =
            WEB_A11Y_NODE_ELEMENTS.with(|cell: &RefCell<HashMap<NodeId, Element>>| {
                cell.try_borrow()
                    .map(|map: Ref<'_, HashMap<NodeId, Element>>| !map.is_empty())
                    .unwrap_or(false)
            });
        if has_cached {
            WEB_A11Y_NODE_ELEMENTS.with(|cell: &RefCell<HashMap<NodeId, Element>>| {
                if let Ok(mut map) = cell.try_borrow_mut() {
                    map.clear();
                }
            });
            WEB_A11Y_NODE_TAGS.with(|cell: &RefCell<HashMap<NodeId, A11yDomTag>>| {
                if let Ok(mut map) = cell.try_borrow_mut() {
                    map.clear();
                }
            });
            initialized = false;
        }
    }
    let plan: A11yDomReconcilePlan =
        WEB_A11Y_NODE_TAGS.with(|cell: &RefCell<HashMap<NodeId, A11yDomTag>>| {
            cell.try_borrow()
                .map(|tags: Ref<'_, HashMap<NodeId, A11yDomTag>>| {
                    tree.plan_dom_reconcile(diff, &tags, initialized)
                })
                .unwrap_or_default()
        });
    if plan.is_noop() {
        WEB_A11Y_INITIALIZED.with(|flag: &Cell<bool>| flag.set(true));
        return;
    }
    let nodes: &[A11yNode] = tree.get_nodes().as_slice();
    let mut by_id: HashMap<NodeId, &A11yNode> = HashMap::with_capacity(nodes.len());
    let mut child_ids: HashSet<NodeId> = HashSet::with_capacity(nodes.len());
    for node in nodes.iter() {
        let _: Option<&A11yNode> = by_id.insert(node.get_id(), node);
        if A11yDomTag::from_role(node.get_props().get_role()) != A11yDomTag::Input {
            for &cid in node.get_children().iter() {
                if cid != node.get_id() {
                    let _: bool = child_ids.insert(cid);
                }
            }
        }
    }
    for &rem_id in plan.get_remove().iter() {
        let removed_el: Option<Element> =
            WEB_A11Y_NODE_ELEMENTS.with(|cell: &RefCell<HashMap<NodeId, Element>>| {
                cell.try_borrow_mut()
                    .ok()
                    .and_then(|mut map: RefMut<'_, HashMap<NodeId, Element>>| map.remove(&rem_id))
            });
        WEB_A11Y_NODE_TAGS.with(|cell: &RefCell<HashMap<NodeId, A11yDomTag>>| {
            if let Ok(mut map) = cell.try_borrow_mut() {
                let _: Option<A11yDomTag> = map.remove(&rem_id);
            }
        });
        if let Some(el) = removed_el {
            el.remove();
        }
    }
    for &new_id in plan.get_create().iter() {
        let Some(node) = by_id.get(&new_id).copied() else {
            continue;
        };
        let tag: A11yDomTag = A11yDomTag::from_role(node.get_props().get_role());
        let tag_name: &str = match tag {
            A11yDomTag::Div => WEB_A11Y_DIV_TAG,
            A11yDomTag::Button => WEB_A11Y_BUTTON_TAG,
            A11yDomTag::Input => WEB_A11Y_INPUT_TAG,
        };
        let Ok(el) = doc.create_element(tag_name) else {
            continue;
        };
        web_patch_a11y_element(&el, node, tag);
        WEB_A11Y_NODE_ELEMENTS.with(|cell: &RefCell<HashMap<NodeId, Element>>| {
            if let Ok(mut map) = cell.try_borrow_mut() {
                let _: Option<Element> = map.insert(new_id, el);
            }
        });
        WEB_A11Y_NODE_TAGS.with(|cell: &RefCell<HashMap<NodeId, A11yDomTag>>| {
            if let Ok(mut map) = cell.try_borrow_mut() {
                let _: Option<A11yDomTag> = map.insert(new_id, tag);
            }
        });
    }
    for &patch_id in plan.get_patch_in_place().iter() {
        let Some(node) = by_id.get(&patch_id).copied() else {
            continue;
        };
        let tag: A11yDomTag = A11yDomTag::from_role(node.get_props().get_role());
        let el_opt: Option<Element> =
            WEB_A11Y_NODE_ELEMENTS.with(|cell: &RefCell<HashMap<NodeId, Element>>| {
                cell.try_borrow()
                    .ok()
                    .and_then(|map: Ref<'_, HashMap<NodeId, Element>>| map.get(&patch_id).cloned())
            });
        if let Some(el) = el_opt {
            web_patch_a11y_element(&el, node, tag);
        }
    }
    for &parent_opt in plan.get_reorder_parents().iter() {
        match parent_opt {
            None => {
                let desired: Vec<Element> =
                    WEB_A11Y_NODE_ELEMENTS.with(|cell: &RefCell<HashMap<NodeId, Element>>| {
                        let Ok(map) = cell.try_borrow() else {
                            return Vec::new();
                        };
                        let mut out: Vec<Element> = Vec::new();
                        for node in nodes.iter() {
                            if !child_ids.contains(&node.get_id())
                                && let Some(el) = map.get(&node.get_id())
                            {
                                out.push(el.clone());
                            }
                        }
                        out
                    });
                web_reconcile_child_order(&root_el, &desired);
            }
            Some(parent_id) => {
                let Some(parent_node) = by_id.get(&parent_id).copied() else {
                    continue;
                };
                if A11yDomTag::from_role(parent_node.get_props().get_role()) == A11yDomTag::Input {
                    continue;
                }
                let parent_and_children: Option<(Element, Vec<Element>)> = WEB_A11Y_NODE_ELEMENTS
                    .with(|cell: &RefCell<HashMap<NodeId, Element>>| {
                        let Ok(map) = cell.try_borrow() else {
                            return None;
                        };
                        let parent_el: Element = map.get(&parent_id)?.clone();
                        let mut out: Vec<Element> =
                            Vec::with_capacity(parent_node.get_children().len());
                        for &cid in parent_node.get_children().iter() {
                            if cid != parent_id
                                && let Some(child_el) = map.get(&cid)
                            {
                                out.push(child_el.clone());
                            }
                        }
                        Some((parent_el, out))
                    });
                if let Some((parent_el, desired)) = parent_and_children {
                    web_reconcile_child_order(&parent_el, &desired);
                }
            }
        }
    }
    WEB_A11Y_INITIALIZED.with(|flag: &Cell<bool>| flag.set(true));
}

/// Announces `announcement` through the visually hidden polite or assertive `aria-live` DOM region.
///
/// # Arguments
///
/// - `&A11yAnnouncement` - Live announcement payload and politeness level.
pub(crate) fn web_announce_a11y(announcement: &A11yAnnouncement) {
    if announcement.get_politeness() == A11yLiveRegion::Off
        || announcement.get_message().trim().is_empty()
    {
        return;
    }
    let Some(win) = window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let (dom_id, role): (&str, &str) = match announcement.get_politeness() {
        A11yLiveRegion::Assertive => (WEB_A11Y_LIVE_ASSERTIVE_ID, ROLE_ARIA_ALERT),
        A11yLiveRegion::Polite | A11yLiveRegion::Off => (WEB_A11Y_LIVE_POLITE_ID, ROLE_ARIA_STATUS),
    };
    let Some(el) = web_ensure_a11y_container(&doc, dom_id, role) else {
        return;
    };
    let _: Result<(), JsValue> =
        el.set_attribute(WEB_ATTR_ARIA_LIVE, announcement.get_politeness().as_str());
    let _: Result<(), JsValue> = el.set_attribute(WEB_ATTR_ARIA_ATOMIC, WEB_ATTR_TRUE);
    el.set_text_content(Some(""));
    el.set_text_content(Some(announcement.get_message()));
}

/// Queries browser dark-mode preference using the event-updated cache when attached, or `window.matchMedia("(prefers-color-scheme: dark)")` otherwise.
///
/// # Returns
///
/// - `ThemeMode` - Detected browser appearance mode.
#[must_use]
pub(crate) fn web_system_theme() -> ThemeMode {
    if WEB_DARK_MEDIA_LISTENER_ATTACHED.with(Cell::get)
        && let Some(cached) = WEB_CACHED_THEME.with(Cell::get)
    {
        return cached;
    }
    web_query_system_theme_live()
}

/// Queries live browser dark-mode preference via `window.matchMedia("(prefers-color-scheme: dark)")`.
///
/// # Returns
///
/// - `ThemeMode` - Live browser appearance mode.
#[must_use]
fn web_query_system_theme_live() -> ThemeMode {
    let Some(win) = window() else {
        return ThemeMode::Light;
    };
    let matches_dark: bool = win
        .match_media(WEB_DARK_MEDIA_QUERY)
        .ok()
        .flatten()
        .map(|mql: MediaQueryList| mql.matches())
        .unwrap_or(false);
    if matches_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// Registers a one-time browser `matchMedia("(prefers-color-scheme: dark)")` `change` listener updating `WEB_CACHED_THEME` and waking demand-driven rendering immediately.
pub(crate) fn web_attach_dark_mode_listener() {
    let already: bool = WEB_DARK_MEDIA_LISTENER_ATTACHED.with(Cell::get);
    if already {
        return;
    }
    let Some(win) = window() else {
        return;
    };
    let Ok(Some(mql)) = win.match_media(WEB_DARK_MEDIA_QUERY) else {
        return;
    };
    let initial_theme: ThemeMode = if mql.matches() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    WEB_CACHED_THEME.with(|cell: &Cell<Option<ThemeMode>>| cell.set(Some(initial_theme)));
    let mql_cb: MediaQueryList = mql.clone();
    let on_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_ev: JsValue| {
        let next_theme: ThemeMode = if mql_cb.matches() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        WEB_CACHED_THEME.with(|cell: &Cell<Option<ThemeMode>>| cell.set(Some(next_theme)));
        notify_frame_needed();
    }) as Box<dyn FnMut(JsValue)>);
    let attached_modern: bool = mql
        .add_event_listener_with_callback(WEB_EVENT_CHANGE, on_change.as_ref().unchecked_ref())
        .is_ok();
    let attached_legacy: bool = if attached_modern {
        false
    } else if let Ok(add_listener_val) =
        Reflect::get(&mql, &JsValue::from_str(WEB_METHOD_ADD_LISTENER))
        && let Ok(add_listener_fn) = add_listener_val.dyn_into::<Function>()
    {
        add_listener_fn
            .call1(&mql, on_change.as_ref().unchecked_ref())
            .is_ok()
    } else {
        false
    };
    if attached_modern || attached_legacy {
        on_change.forget();
        WEB_DARK_MEDIA_LISTENER_ATTACHED.with(|flag: &Cell<bool>| flag.set(true));
    }
}

/// Registers one-time `window` (`orientationchange`, `resize`) and `visualViewport` (`resize`, `scroll`) listeners invalidating cached safe-area insets and waking demand-driven rendering immediately.
pub(crate) fn web_attach_viewport_listeners() {
    let already: bool = WEB_VIEWPORT_LISTENER_ATTACHED.with(Cell::get);
    if already {
        return;
    }
    let Some(win) = window() else {
        return;
    };
    let on_viewport: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_ev: JsValue| {
        WEB_CACHED_SAFE_AREA.with(|cell: &Cell<Option<SafeAreaInsets>>| cell.set(None));
        WEB_SAFE_AREA_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
        refresh_web_form_factor_cache();
        notify_frame_needed();
    }) as Box<dyn FnMut(JsValue)>);
    let cb: &Function = on_viewport.as_ref().unchecked_ref();
    let attached_orient: bool = win
        .add_event_listener_with_callback(WEB_EVENT_ORIENTATION_CHANGE, cb)
        .is_ok();
    let attached_resize: bool = win
        .add_event_listener_with_callback(WEB_EVENT_RESIZE, cb)
        .is_ok();
    if let Some(doc) = win.document() {
        drop(doc.add_event_listener_with_callback(WEB_EVENT_FULLSCREEN_CHANGE, cb));
        drop(doc.add_event_listener_with_callback(WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE, cb));
    }
    let mut attached_vv: bool = false;
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
        && let Ok(add_val) = Reflect::get(&vv, &JsValue::from_str(WEB_METHOD_ADD_EVENT_LISTENER))
        && let Ok(add_fn) = add_val.dyn_into::<Function>()
    {
        let vv_resize: bool = add_fn
            .call2(&vv, &JsValue::from_str(WEB_EVENT_RESIZE), cb.as_ref())
            .is_ok();
        let vv_scroll: bool = add_fn
            .call2(&vv, &JsValue::from_str(WEB_EVENT_SCROLL), cb.as_ref())
            .is_ok();
        attached_vv = vv_resize || vv_scroll;
    }
    let attached_window: bool = attached_orient || attached_resize;
    if attached_window || attached_vv {
        on_viewport.forget();
        WEB_VIEWPORT_LISTENER_ATTACHED.with(|flag: &Cell<bool>| flag.set(true));
    }
}

/// Registers one-time `visibilitychange`, `online`, `offline`, and `languagechange` listeners so `WebPlatform::poll_events` makes zero JS calls in steady state.
pub(crate) fn web_attach_system_state_listeners() {
    let already: bool = WEB_SYSTEM_STATE_LISTENERS_ATTACHED.with(Cell::get);
    if already {
        return;
    }
    let Some(win) = window() else {
        return;
    };
    let initial_hidden: bool = web_query_document_hidden_live();
    let initial_online: bool = web_query_navigator_online_live();
    let initial_locale: String = web_query_navigator_locale_live();
    WEB_CACHED_HIDDEN.with(|cell: &Cell<Option<bool>>| cell.set(Some(initial_hidden)));
    WEB_CACHED_ONLINE.with(|cell: &Cell<Option<bool>>| cell.set(Some(initial_online)));
    WEB_CACHED_LOCALE.with(|cell: &RefCell<Option<String>>| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            *guard = Some(initial_locale);
        }
    });
    let mut attached_vis: bool = false;
    if let Some(doc) = win.document() {
        let on_vis: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_ev: JsValue| {
            let hidden_now: bool = web_query_document_hidden_live();
            WEB_CACHED_HIDDEN.with(|cell: &Cell<Option<bool>>| cell.set(Some(hidden_now)));
            notify_frame_needed();
        })
            as Box<dyn FnMut(JsValue)>);
        if doc
            .add_event_listener_with_callback(
                WEB_EVENT_VISIBILITY_CHANGE,
                on_vis.as_ref().unchecked_ref(),
            )
            .is_ok()
        {
            on_vis.forget();
            attached_vis = true;
        }
    }
    let on_online: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_ev: JsValue| {
        WEB_CACHED_ONLINE.with(|cell: &Cell<Option<bool>>| cell.set(Some(true)));
        notify_frame_needed();
    }) as Box<dyn FnMut(JsValue)>);
    let attached_online: bool = win
        .add_event_listener_with_callback(WEB_EVENT_ONLINE, on_online.as_ref().unchecked_ref())
        .is_ok();
    if attached_online {
        on_online.forget();
    }
    let on_offline: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_ev: JsValue| {
        WEB_CACHED_ONLINE.with(|cell: &Cell<Option<bool>>| cell.set(Some(false)));
        notify_frame_needed();
    }) as Box<dyn FnMut(JsValue)>);
    let attached_offline: bool = win
        .add_event_listener_with_callback(WEB_EVENT_OFFLINE, on_offline.as_ref().unchecked_ref())
        .is_ok();
    if attached_offline {
        on_offline.forget();
    }
    let on_lang: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_ev: JsValue| {
        let next_locale: String = web_query_navigator_locale_live();
        WEB_CACHED_LOCALE.with(|cell: &RefCell<Option<String>>| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                *guard = Some(next_locale);
            }
        });
        notify_frame_needed();
    }) as Box<dyn FnMut(JsValue)>);
    let attached_lang: bool = win
        .add_event_listener_with_callback(
            WEB_EVENT_LANGUAGE_CHANGE,
            on_lang.as_ref().unchecked_ref(),
        )
        .is_ok();
    if attached_lang {
        on_lang.forget();
    }
    if attached_vis && attached_online && attached_offline && attached_lang {
        WEB_SYSTEM_STATE_LISTENERS_ATTACHED.with(|flag: &Cell<bool>| flag.set(true));
    }
}

/// Registers one-time capture-phase `pointerdown`, `mousedown`, `touchstart`, and `keydown` listeners on `window` so browser Web Audio unlocks synchronously inside the user's first gesture (and re-unlocks after iOS `"interrupted"` states) with an O(1) fast-path once running.
pub(crate) fn web_attach_audio_unlock_listeners() {
    let already: bool = WEB_AUDIO_UNLOCK_LISTENERS_ATTACHED.with(Cell::get);
    if already {
        return;
    }
    let Some(win) = window() else {
        return;
    };
    let on_gesture: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_ev: JsValue| {
        if !web_audio_is_unlocked_and_running() {
            let _: bool = web_audio_unlock_gesture();
        }
    }) as Box<dyn FnMut(JsValue)>);
    let cb: &Function = on_gesture.as_ref().unchecked_ref();
    let attached_ptr: bool = win
        .add_event_listener_with_callback_and_bool(WEB_EVENT_POINTER_DOWN, cb, true)
        .is_ok();
    let attached_mouse: bool = win
        .add_event_listener_with_callback_and_bool(WEB_EVENT_MOUSE_DOWN, cb, true)
        .is_ok();
    let attached_touch: bool = win
        .add_event_listener_with_callback_and_bool(WEB_EVENT_TOUCH_START, cb, true)
        .is_ok();
    let attached_key: bool = win
        .add_event_listener_with_callback_and_bool(WEB_EVENT_KEY_DOWN, cb, true)
        .is_ok();
    let any_attached: bool =
        [attached_ptr, attached_mouse, attached_touch, attached_key].contains(&true);
    if any_attached {
        on_gesture.forget();
        WEB_AUDIO_UNLOCK_LISTENERS_ATTACHED.with(|flag: &Cell<bool>| flag.set(true));
    }
}

/// Reads a UTF-8 string from `window.localStorage` (`None` when unavailable or restricted).
///
/// # Arguments
///
/// - `&str` - Preference key.
///
/// # Returns
///
/// - `Option<String>` - Stored preference value when present.
#[must_use]
pub(crate) fn web_local_storage_get(key: &str) -> Option<String> {
    let win: Window = window()?;
    let storage: JsValue = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_LOCAL_STORAGE))
        .ok()
        .filter(|val: &JsValue| !val.is_null() && !val.is_undefined())?;
    let get_fn: Function = Reflect::get(&storage, &JsValue::from_str(WEB_METHOD_GET_ITEM))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let result: JsValue = get_fn.call1(&storage, &JsValue::from_str(key)).ok()?;
    result.as_string()
}

/// Persists a UTF-8 string into `window.localStorage` (`false` when restricted or quota exceeded).
///
/// # Arguments
///
/// - `&str` - Preference key.
/// - `&str` - Preference value.
///
/// # Returns
///
/// - `bool` - `true` when `localStorage.setItem` succeeded.
#[must_use]
pub(crate) fn web_local_storage_set(key: &str, value: &str) -> bool {
    let Some(win) = window() else {
        return false;
    };
    let Ok(storage) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_LOCAL_STORAGE)) else {
        return false;
    };
    if storage.is_null() || storage.is_undefined() {
        return false;
    }
    let Ok(set_val) = Reflect::get(&storage, &JsValue::from_str(WEB_METHOD_SET_ITEM)) else {
        return false;
    };
    let Ok(set_fn) = set_val.dyn_into::<Function>() else {
        return false;
    };
    set_fn
        .call2(&storage, &JsValue::from_str(key), &JsValue::from_str(value))
        .is_ok()
}

/// Removes `key` from `window.localStorage` (`false` when restricted).
///
/// # Arguments
///
/// - `&str` - Preference key.
///
/// # Returns
///
/// - `bool` - `true` when `localStorage.removeItem` succeeded.
#[must_use]
pub(crate) fn web_local_storage_remove(key: &str) -> bool {
    let Some(win) = window() else {
        return false;
    };
    let Ok(storage) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_LOCAL_STORAGE)) else {
        return false;
    };
    if storage.is_null() || storage.is_undefined() {
        return false;
    }
    let Ok(rem_val) = Reflect::get(&storage, &JsValue::from_str(WEB_METHOD_REMOVE_ITEM)) else {
        return false;
    };
    let Ok(rem_fn) = rem_val.dyn_into::<Function>() else {
        return false;
    };
    rem_fn.call1(&storage, &JsValue::from_str(key)).is_ok()
}

/// Clears `window.localStorage` (`false` when restricted).
///
/// # Returns
///
/// - `bool` - `true` when `localStorage.clear` succeeded.
#[must_use]
pub(crate) fn web_local_storage_clear() -> bool {
    let Some(win) = window() else {
        return false;
    };
    let Ok(storage) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_LOCAL_STORAGE)) else {
        return false;
    };
    if storage.is_null() || storage.is_undefined() {
        return false;
    }
    let Ok(clr_val) = Reflect::get(&storage, &JsValue::from_str(WEB_METHOD_CLEAR)) else {
        return false;
    };
    let Ok(clr_fn) = clr_val.dyn_into::<Function>() else {
        return false;
    };
    clr_fn.call0(&storage).is_ok()
}

/// Requests best-effort persistent browser storage via `navigator.storage.persist()` without eval, silently ignoring rejection.
///
/// # Returns
///
/// - `bool` - `true` when `navigator.storage.persist` was available and invoked.
#[must_use]
pub(crate) fn web_request_persistent_storage() -> bool {
    let Some(win) = window() else {
        return false;
    };
    let Ok(nav) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_NAVIGATOR)) else {
        return false;
    };
    if nav.is_null() || nav.is_undefined() {
        return false;
    }
    let Ok(storage_mgr) = Reflect::get(&nav, &JsValue::from_str(WEB_PROP_STORAGE)) else {
        return false;
    };
    if storage_mgr.is_null() || storage_mgr.is_undefined() {
        return false;
    }
    web_invoke_promise_method(&storage_mgr, WEB_METHOD_PERSIST)
}

/// Queries the browser's `window.devicePixelRatio`, clamped to `[WEB_DPR_MIN, WEB_DPR_MAX]` so mobile/web canvases never downscale below 1x physical pixels.
///
/// # Returns
///
/// - `f32` - Device pixel ratio clamped to `[WEB_DPR_MIN, WEB_DPR_MAX]`.
#[must_use]
pub(crate) fn web_device_pixel_ratio() -> f32 {
    window()
        .map(|width_val: Window| {
            let raw: f64 = width_val.device_pixel_ratio();
            if raw.is_finite() && raw > 0.0 {
                (raw as f32).clamp(WEB_DPR_MIN, WEB_DPR_MAX)
            } else {
                1.0
            }
        })
        .unwrap_or(1.0)
}

/// Opens an external HTTP(S) URL in a new browser tab with `noopener,noreferrer`.
///
/// # Arguments
///
/// - `&str` - Validated `http://` or `https://` URL string.
///
/// # Returns
///
/// - `bool` - `true` when `window.open` succeeded without error.
#[must_use]
pub(crate) fn web_open_external_url(url: &str) -> bool {
    let Some(win) = window() else {
        return false;
    };
    win.open_with_url_and_target_and_features(url, WEB_OPEN_TARGET_BLANK, WEB_OPEN_FEATURES_SAFE)
        .is_ok()
}

/// Attaches a click handler to a Web `Notification` instance that focuses the tab and dispatches `SystemEvent::DeepLink` when `target_route` is non-empty.
///
/// # Arguments
///
/// - `&JsValue` - Constructed browser `Notification` object.
/// - `&str` - Optional deep-link URI navigated on click.
fn web_attach_notification_click(notif_val: &JsValue, target_route: &str) {
    let route_owned: String = target_route.trim().to_string();
    let cb: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        if let Some(win) = window() {
            let _: Result<(), JsValue> = win.focus();
        }
        if !route_owned.is_empty() {
            dispatch_system_event_listeners(&SystemEvent::DeepLink(route_owned.clone()));
            notify_frame_needed();
        }
    }) as Box<dyn FnMut(JsValue)>);
    let _: Result<bool, JsValue> = Reflect::set(
        notif_val,
        &JsValue::from_str(WEB_JS_ONCLICK),
        cb.as_ref().unchecked_ref(),
    );
    cb.forget();
}

/// Posts a standard browser `Notification` with click-to-focus and optional deep-link navigation.
///
/// # Arguments
///
/// - `&str` - Stable notification tag identifier.
/// - `&str` - Notification title.
/// - `&str` - Notification body text.
/// - `bool` - Whether alert sound is suppressed.
/// - `&str` - Optional deep-link URI navigated when clicked.
///
/// # Returns
///
/// - `bool` - `true` when browser notification permission was granted and notification constructed.
pub(crate) fn web_send_notification(
    id: &str,
    title: &str,
    body: &str,
    silent: bool,
    target_route: &str,
) -> bool {
    if let Ok(ctor_val) = Reflect::get(&global(), &JsValue::from_str(WEB_JS_NOTIFICATION))
        && let Ok(ctor) = ctor_val.dyn_into::<Function>()
        && let Ok(perm) = Reflect::get(ctor.as_ref(), &JsValue::from_str(WEB_JS_PERMISSION))
        && perm.as_string().as_deref() == Some(WEB_JS_GRANTED)
    {
        let opts: Object = Object::new();
        let _: Result<bool, JsValue> = Reflect::set(
            &opts,
            &JsValue::from_str(WEB_JS_BODY),
            &JsValue::from_str(body),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &opts,
            &JsValue::from_str(WEB_JS_TAG),
            &JsValue::from_str(id),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &opts,
            &JsValue::from_str(WEB_JS_SILENT),
            &JsValue::from_bool(silent),
        );
        let args: Array = Array::of2(&JsValue::from_str(title), &opts.into());
        if let Ok(notif_val) = Reflect::construct(&ctor, &args) {
            web_attach_notification_click(&notif_val, target_route);
            return true;
        }
    }
    false
}

/// Emits a tagged browser `Notification` (when already granted) and reflects download percentage in `document.title`.
///
/// # Arguments
///
/// - `&str` - Stable notification tag replacing prior updates.
/// - `&str` - Notification title.
/// - `&str` - Notification body text.
/// - `Option<u8>` - Optional completion percentage (`0..=100`).
/// - `bool` - Whether the operation is still ongoing.
/// - `&str` - Optional deep-link URI navigated when clicked.
///
/// # Returns
///
/// - `bool` - `true` when browser notification or tab-title update succeeded.
pub(crate) fn web_notify_progress(
    id: &str,
    title: &str,
    body: &str,
    progress_percent: Option<u8>,
    ongoing: bool,
    target_route: &str,
) -> bool {
    let mut updated: bool = false;
    if let Some(doc) = window().and_then(|win: Window| win.document()) {
        let next_title: String = if ongoing {
            match progress_percent {
                Some(pct) => format!("[{pct}%] {title}"),
                None => format!("[...] {title}"),
            }
        } else {
            title.to_string()
        };
        doc.set_title(&next_title);
        updated = true;
    }
    if web_send_notification(id, title, body, ongoing, target_route) {
        updated = true;
    }
    updated
}

/// Clears any ongoing progress prefix from `document.title` when a download is cancelled.
pub(crate) fn web_cancel_progress_notification() {
    if let Some(doc) = window().and_then(|win: Window| win.document()) {
        let cur: String = doc.title();
        if cur.starts_with('[')
            && let Some(pos) = cur.find("] ")
        {
            doc.set_title(&cur[pos + 2..]);
        }
    }
}

/// Mounts or reuses the pooled embedded WebView sheet `<iframe>` inside `document.body` on WebAssembly.
///
/// # Arguments
///
/// - `&str` - Validated `http://` or `https://` URL string.
/// - `&str` - Accessible sheet title for the `<iframe>`.
///
/// # Returns
///
/// - `bool` - `true` when the embedded `<iframe>` was created or updated.
pub(crate) fn web_webview_open(url: &str, title: &str) -> bool {
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return false;
    };
    let iframe_el: Element = if let Some(existing) = doc.get_element_by_id(WEB_WEBVIEW_IFRAME_ID) {
        existing
    } else {
        let Ok(created) = doc.create_element(WEB_TAG_IFRAME) else {
            return false;
        };
        drop(created.set_attribute(WEB_ATTR_ID, WEB_WEBVIEW_IFRAME_ID));
        drop(created.set_attribute(WEB_ATTR_REFERRER_POLICY, WEB_REFERRER_POLICY_STRICT));
        drop(created.set_attribute(WEB_ATTR_STYLE, WEB_WEBVIEW_HIDDEN_STYLE));
        let Some(body_el) = doc.body() else {
            return false;
        };
        if body_el.append_child(&created).is_err() {
            return false;
        }
        WEB_WEBVIEW_FRAME_CACHE.with(|cache: &Cell<Option<WebWebViewFrameCache>>| {
            cache.set(Some(WebWebViewFrameCache {
                left_px: 0.0,
                top_px: 0.0,
                width_px: 0.0,
                height_px: 0.0,
                alpha_val: 0.0,
                visible: false,
            }));
        });
        created
    };
    drop(iframe_el.set_attribute(WEB_ATTR_TITLE, title));
    iframe_el.set_attribute(WEB_ATTR_SRC, url).is_ok()
}

/// Synchronizes the GPU-composited `translate3d` geometry and opacity of the pooled embedded WebView `<iframe>` on WebAssembly, skipping redundant DOM writes.
///
/// # Arguments
///
/// - `f32` - Left coordinate in logical CSS pixels.
/// - `f32` - Top coordinate in logical CSS pixels.
/// - `f32` - Width in logical CSS pixels.
/// - `f32` - Height in logical CSS pixels.
/// - `f32` - Effective opacity in `0.0..=1.0`.
///
/// # Returns
///
/// - `bool` - `true` when the embedded `<iframe>` style updated or already matched.
pub(crate) fn web_webview_frame(
    left_px: f32,
    top_px: f32,
    width_px: f32,
    height_px: f32,
    alpha_val: f32,
) -> bool {
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return false;
    };
    let Some(iframe_el) = doc.get_element_by_id(WEB_WEBVIEW_IFRAME_ID) else {
        return false;
    };
    let is_visible: bool =
        width_px >= 1.0 && height_px >= 1.0 && alpha_val > WEB_WEBVIEW_ALPHA_EPSILON;
    let prev_cache: Option<WebWebViewFrameCache> =
        WEB_WEBVIEW_FRAME_CACHE.with(|cache: &Cell<Option<WebWebViewFrameCache>>| cache.get());
    if !is_visible {
        if let Some(prev) = prev_cache
            && !prev.get_visible()
        {
            return true;
        }
        let ok: bool = iframe_el
            .set_attribute(WEB_ATTR_STYLE, WEB_WEBVIEW_HIDDEN_STYLE)
            .is_ok();
        WEB_WEBVIEW_FRAME_CACHE.with(|cache: &Cell<Option<WebWebViewFrameCache>>| {
            cache.set(Some(WebWebViewFrameCache {
                left_px: 0.0,
                top_px: 0.0,
                width_px: 0.0,
                height_px: 0.0,
                alpha_val: 0.0,
                visible: false,
            }));
        });
        return ok;
    }
    if let Some(prev) = prev_cache
        && prev.get_visible()
        && (prev.get_left_px() - left_px).abs() <= WEB_WEBVIEW_POS_EPSILON
        && (prev.get_top_px() - top_px).abs() <= WEB_WEBVIEW_POS_EPSILON
        && (prev.get_width_px() - width_px).abs() <= WEB_WEBVIEW_POS_EPSILON
        && (prev.get_height_px() - height_px).abs() <= WEB_WEBVIEW_POS_EPSILON
        && (prev.get_alpha_val() - alpha_val).abs() <= WEB_WEBVIEW_ALPHA_EPSILON
    {
        return true;
    }
    let pointer_css: &str = if alpha_val >= 0.98 {
        WEB_POINTER_EVENTS_AUTO
    } else {
        WEB_POINTER_EVENTS_NONE
    };
    let inline_css: String = format!(
        "position:fixed;left:0;top:0;width:{width_px:.2}px;height:{height_px:.2}px;transform:translate3d({left_px:.2}px,{top_px:.2}px,0);will-change:transform,opacity;border:0;z-index:20;background:#ffffff;display:block;pointer-events:{pointer_css};opacity:{alpha_val:.3};"
    );
    let ok: bool = iframe_el.set_attribute(WEB_ATTR_STYLE, &inline_css).is_ok();
    WEB_WEBVIEW_FRAME_CACHE.with(|cache: &Cell<Option<WebWebViewFrameCache>>| {
        cache.set(Some(WebWebViewFrameCache {
            left_px,
            top_px,
            width_px,
            height_px,
            alpha_val,
            visible: true,
        }));
    });
    ok
}

/// Reloads the active embedded WebView `<iframe>` on WebAssembly by re-assigning its `src` URL.
///
/// # Arguments
///
/// - `&str` - Active URL to reload.
///
/// # Returns
///
/// - `bool` - `true` when the embedded `<iframe>` existed and reloaded.
pub(crate) fn web_webview_reload(url: &str) -> bool {
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return false;
    };
    let Some(iframe_el) = doc.get_element_by_id(WEB_WEBVIEW_IFRAME_ID) else {
        return false;
    };
    iframe_el.set_attribute(WEB_ATTR_SRC, url).is_ok()
}

/// Resets to `about:blank` and hides the pooled embedded WebView `<iframe>` overlay without detaching it from the DOM on WebAssembly.
///
/// # Returns
///
/// - `bool` - `true` when an active embedded `<iframe>` was found, cleared, and hidden.
pub(crate) fn web_webview_close() -> bool {
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return false;
    };
    let Some(iframe_el) = doc.get_element_by_id(WEB_WEBVIEW_IFRAME_ID) else {
        WEB_WEBVIEW_FRAME_CACHE.with(|cache: &Cell<Option<WebWebViewFrameCache>>| {
            cache.set(None);
        });
        return false;
    };
    drop(iframe_el.set_attribute(WEB_ATTR_SRC, WEB_WEBVIEW_BLANK_URL));
    drop(iframe_el.set_attribute(WEB_ATTR_STYLE, WEB_WEBVIEW_HIDDEN_STYLE));
    WEB_WEBVIEW_FRAME_CACHE.with(|cache: &Cell<Option<WebWebViewFrameCache>>| {
        cache.set(Some(WebWebViewFrameCache {
            left_px: 0.0,
            top_px: 0.0,
            width_px: 0.0,
            height_px: 0.0,
            alpha_val: 0.0,
            visible: false,
        }));
    });
    true
}

/// Removes the pooled embedded WebView `<iframe>` overlay from the DOM during full platform teardown on WebAssembly.
///
/// # Returns
///
/// - `bool` - `true` when an embedded `<iframe>` existed and was removed.
pub(crate) fn web_webview_destroy() -> bool {
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return false;
    };
    WEB_WEBVIEW_FRAME_CACHE.with(|cache: &Cell<Option<WebWebViewFrameCache>>| {
        cache.set(None);
    });
    if let Some(iframe_el) = doc.get_element_by_id(WEB_WEBVIEW_IFRAME_ID) {
        drop(iframe_el.set_attribute(WEB_ATTR_SRC, WEB_WEBVIEW_BLANK_URL));
        iframe_el.remove();
        return true;
    }
    false
}

/// Queries live browser visual-viewport CSS size and offsets, comparing against the layout viewport so mobile virtual keyboards never stretch the canvas.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&Document` - Active browser document.
/// - `f64` - Fallback CSS width in logical pixels.
/// - `f64` - Fallback CSS height in logical pixels.
///
/// # Returns
///
/// - `WebViewportCssGeometry` - Visual-viewport CSS bounds, offsets, and layout-viewport match flag.
#[must_use]
pub(crate) fn web_query_viewport_css_geometry(
    win: &Window,
    doc: &Document,
    fallback_w: f64,
    fallback_h: f64,
) -> WebViewportCssGeometry {
    let (layout_w, layout_h): (f64, f64) = if let Some(root) = doc.document_element() {
        let cw: f64 = f64::from(root.client_width());
        let ch: f64 = f64::from(root.client_height());
        if cw >= 64.0 && ch >= 64.0 {
            (cw, ch)
        } else {
            let iw: f64 = win
                .inner_width()
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0)
                .unwrap_or(fallback_w.max(64.0));
            let ih: f64 = win
                .inner_height()
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|val: &f64| val.is_finite() && *val >= 64.0)
                .unwrap_or(fallback_h.max(64.0));
            (iw, ih)
        }
    } else {
        let iw: f64 = win
            .inner_width()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|val: &f64| val.is_finite() && *val >= 64.0)
            .unwrap_or(fallback_w.max(64.0));
        let ih: f64 = win
            .inner_height()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|val: &f64| val.is_finite() && *val >= 64.0)
            .unwrap_or(fallback_h.max(64.0));
        (iw, ih)
    };
    if let Ok(vv) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_VISUAL_VIEWPORT))
        && !vv.is_null()
        && !vv.is_undefined()
    {
        let vv_scale: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_SCALE))
            .ok()
            .and_then(|item_val: JsValue| item_val.as_f64())
            .filter(|tex_v: &f64| tex_v.is_finite() && *tex_v > 0.0)
            .unwrap_or(1.0);
        if vv_scale <= WEB_PINCH_ZOOM_THRESHOLD {
            let vw: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_WIDTH))
                .ok()
                .and_then(|bary_v: JsValue| bary_v.as_f64())
                .filter(|sample_val: &f64| sample_val.is_finite() && *sample_val >= 64.0);
            let vh: Option<f64> = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_HEIGHT))
                .ok()
                .and_then(|item_val_primary: JsValue| item_val_primary.as_f64())
                .filter(|item_val_secondary: &f64| {
                    item_val_secondary.is_finite() && *item_val_secondary >= 64.0
                });
            if let (Some(width_val), Some(height_val)) = (vw, vh) {
                let offset_left: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_LEFT))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .filter(|val: &f64| val.is_finite())
                    .unwrap_or(0.0)
                    .max(0.0);
                let offset_top: f64 = Reflect::get(&vv, &JsValue::from_str(WEB_PROP_OFFSET_TOP))
                    .ok()
                    .and_then(|val: JsValue| val.as_f64())
                    .filter(|val: &f64| val.is_finite())
                    .unwrap_or(0.0)
                    .max(0.0);
                let matches_layout: bool = offset_left.abs() <= 0.5
                    && offset_top.abs() <= 0.5
                    && (width_val - layout_w).abs() <= 1.5
                    && (height_val - layout_h).abs() <= 1.5;
                return WebViewportCssGeometry::new(
                    width_val,
                    height_val,
                    offset_left,
                    offset_top,
                    matches_layout,
                );
            }
        }
    }
    WebViewportCssGeometry::new(layout_w, layout_h, 0.0, 0.0, true)
}

/// Builds the active foreground `<canvas>` inline CSS binding `left/top/width/height` to `visualViewport` whenever shrunk or panned, or `inset:0;width:100%;height:100%` when matching the layout viewport.
///
/// # Arguments
///
/// - `WebViewportCssGeometry` - Resolved visual-viewport geometry and offsets.
/// - `&str` - Active CSS cursor keyword to preserve.
///
/// # Returns
///
/// - `String` - Complete inline CSS `style` string for the active `<canvas>`.
#[must_use]
pub(crate) fn web_format_canvas_style(geom: WebViewportCssGeometry, cursor: &str) -> String {
    if geom.get_matches_layout_viewport() {
        format!("{WEB_CANVAS_STYLE_PREFIX}{cursor}{WEB_CANVAS_STYLE_SUFFIX}")
    } else {
        let left_px: f64 = geom.get_offset_left();
        let top_px: f64 = geom.get_offset_top();
        let width_px: f64 = geom.get_width();
        let height_px: f64 = geom.get_height();
        format!(
            "{WEB_CANVAS_STYLE_FIXED_PREFIX}left:{left_px:.2}px;top:{top_px:.2}px;width:{width_px:.2}px;height:{height_px:.2}px;{WEB_CANVAS_STYLE_COMMON_MID}{cursor}{WEB_CANVAS_STYLE_SUFFIX}"
        )
    }
}

/// Mutates only the CSS `cursor` property on `canvas.style` without clobbering visual-viewport geometry or formatting the entire inline style string.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Target active `<canvas>` element.
/// - `&str` - CSS cursor keyword (`default`, `pointer`, `text`, etc.).
///
/// # Returns
///
/// - `bool` - `true` when `canvas.style.cursor` was updated in place.
pub(crate) fn web_set_canvas_cursor_style(canvas: &HtmlCanvasElement, cursor: &str) -> bool {
    let Ok(style_obj) = Reflect::get(canvas.as_ref(), &JsValue::from_str(WEB_PROP_STYLE)) else {
        return false;
    };
    if style_obj.is_null() || style_obj.is_undefined() {
        return false;
    }
    Reflect::set(
        &style_obj,
        &JsValue::from_str(WEB_PROP_CURSOR),
        &JsValue::from_str(cursor),
    )
    .unwrap_or(false)
}

/// Synchronizes `canvas`'s inline CSS geometry with the live browser `visualViewport` or layout viewport without clobbering the active cursor.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Target active `<canvas>` element.
/// - `&str` - Active CSS cursor keyword to preserve.
/// - `f64` - Fallback logical CSS width when browser metrics are unavailable.
/// - `f64` - Fallback logical CSS height when browser metrics are unavailable.
/// - `Option<&mut String>` - Optional cached style string used to skip redundant DOM writes.
///
/// # Returns
///
/// - `bool` - `true` when the `<canvas>` inline CSS `style` attribute was updated.
pub(crate) fn web_sync_canvas_css_geometry(
    canvas: &HtmlCanvasElement,
    cursor: &str,
    fallback_w: f64,
    fallback_h: f64,
    last_css: Option<&mut String>,
) -> bool {
    let Some(win) = window() else {
        return false;
    };
    let Some(doc) = win.document() else {
        return false;
    };
    let geom: WebViewportCssGeometry =
        web_query_viewport_css_geometry(&win, &doc, fallback_w, fallback_h);
    let next_style: String = web_format_canvas_style(geom, cursor);
    if let Some(cached) = last_css {
        if *cached == next_style {
            return false;
        }
        *cached = next_style.clone();
    }
    canvas.set_attribute(WEB_ATTR_STYLE, &next_style).is_ok()
}

/// Reads the currently applied CSS cursor keyword from `canvas.style.cursor`, falling back to `WEB_CURSOR_DEFAULT`.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Target `<canvas>` element.
///
/// # Returns
///
/// - `String` - Non-empty CSS cursor keyword.
#[must_use]
pub(crate) fn web_read_canvas_cursor_style(canvas: &HtmlCanvasElement) -> String {
    let Ok(style_obj) = Reflect::get(canvas.as_ref(), &JsValue::from_str(WEB_PROP_STYLE)) else {
        return WEB_CURSOR_DEFAULT.to_string();
    };
    if style_obj.is_null() || style_obj.is_undefined() {
        return WEB_CURSOR_DEFAULT.to_string();
    }
    Reflect::get(&style_obj, &JsValue::from_str(WEB_PROP_CURSOR))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .filter(|s: &String| !s.is_empty())
        .unwrap_or_else(|| WEB_CURSOR_DEFAULT.to_string())
}

/// Returns whether the browser currently holds an active pointer lock (`document.pointerLockElement != null`).
///
/// # Returns
///
/// - `bool` - `true` while any DOM element currently owns browser pointer lock.
#[must_use]
pub(crate) fn web_is_pointer_locked() -> bool {
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return false;
    };
    Reflect::get(
        doc.as_ref(),
        &JsValue::from_str(WEB_PROP_POINTER_LOCK_ELEMENT),
    )
    .ok()
    .map(|val: JsValue| !val.is_null() && !val.is_undefined())
    .unwrap_or(false)
}

/// Registers one-time `pointerlockchange` and `pointerlockerror` listeners on `document` to track pointer-lock state transitions.
pub(crate) fn web_attach_pointer_lock_listeners() {
    if WEB_POINTER_LOCK_LISTENER_ATTACHED.with(Cell::get) {
        return;
    }
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return;
    };
    let on_change: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_ev: JsValue| {
        let locked: bool = web_is_pointer_locked();
        WEB_POINTER_LOCK_ACTIVE.with(|cell: &Cell<bool>| cell.set(locked));
        WEB_POINTER_LOCK_DIRTY.with(|flag: &Cell<bool>| flag.set(true));
        notify_frame_needed();
    }) as Box<dyn FnMut(JsValue)>);
    let cb: &Function = on_change.as_ref().unchecked_ref();
    let ok_change: bool = doc
        .add_event_listener_with_callback(WEB_EVENT_POINTER_LOCK_CHANGE, cb)
        .is_ok();
    let ok_err: bool = doc
        .add_event_listener_with_callback(WEB_EVENT_POINTER_LOCK_ERROR, cb)
        .is_ok();
    if ok_change || ok_err {
        on_change.forget();
        WEB_POINTER_LOCK_ACTIVE.with(|cell: &Cell<bool>| cell.set(web_is_pointer_locked()));
        WEB_POINTER_LOCK_LISTENER_ATTACHED.with(|flag: &Cell<bool>| flag.set(true));
    }
}

/// Consumes the pending browser pointer-lock transition flag if raised since the last poll.
///
/// # Returns
///
/// - `Option<bool>` - New pointer-lock state when a transition occurred.
#[must_use]
pub(crate) fn web_take_pointer_lock_dirty() -> Option<bool> {
    if WEB_POINTER_LOCK_DIRTY.with(|flag: &Cell<bool>| flag.replace(false)) {
        Some(WEB_POINTER_LOCK_ACTIVE.with(Cell::get))
    } else {
        None
    }
}

/// Requests browser Pointer Lock on `canvas` via `canvas.requestPointerLock()`, suppressing rejected-gesture Promises cleanly.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Target foreground `<canvas>` element.
///
/// # Returns
///
/// - `bool` - `true` when `requestPointerLock` was invoked successfully.
pub(crate) fn web_request_pointer_lock(canvas: &HtmlCanvasElement) -> bool {
    web_attach_pointer_lock_listeners();
    web_invoke_promise_method(canvas.as_ref(), WEB_METHOD_REQUEST_POINTER_LOCK)
}

/// Releases any active browser Pointer Lock via `document.exitPointerLock()`.
///
/// # Returns
///
/// - `bool` - `true` when `exitPointerLock` was invoked successfully.
pub(crate) fn web_exit_pointer_lock() -> bool {
    let Some(doc) = window().and_then(|win: Window| win.document()) else {
        return false;
    };
    web_invoke_promise_method(doc.as_ref(), WEB_METHOD_EXIT_POINTER_LOCK)
}

/// Extracts raw relative mouse movement `(movementX, movementY)` from a DOM `PointerEvent`.
///
/// # Arguments
///
/// - `&web_sys::PointerEvent` - Browser DOM pointer event.
///
/// # Returns
///
/// - `Option<Point>` - Raw relative movement delta when pointer-locked or non-zero finite movement is reported.
#[must_use]
pub(crate) fn web_extract_pointer_raw_delta(event: &web_sys::PointerEvent) -> Option<Point> {
    let mx: f64 = Reflect::get(event.as_ref(), &JsValue::from_str(WEB_PROP_MOVEMENT_X))
        .ok()
        .and_then(|val: JsValue| val.as_f64())?;
    let my: f64 = Reflect::get(event.as_ref(), &JsValue::from_str(WEB_PROP_MOVEMENT_Y))
        .ok()
        .and_then(|val: JsValue| val.as_f64())?;
    if !mx.is_finite() || !my.is_finite() {
        return None;
    }
    if web_is_pointer_locked() || mx != 0.0 || my != 0.0 {
        Some(Point::new(mx as f32, my as f32))
    } else {
        None
    }
}

/// Attempts a synchronous clipboard write using a temporary offscreen `<textarea>` and `document.execCommand("copy")`, restoring prior element focus afterward.
///
/// # Arguments
///
/// - `&Document` - Active browser document.
/// - `&str` - UTF-8 text string to copy.
///
/// # Returns
///
/// - `bool` - `true` when `document.execCommand("copy")` reported success.
fn web_write_clipboard_exec_command(doc: &Document, text: &str) -> bool {
    let Some(body) = doc.body() else {
        return false;
    };
    let prev_active: Option<HtmlElement> = doc
        .active_element()
        .and_then(|el: Element| el.dyn_into::<HtmlElement>().ok());
    let Ok(ta_el) = doc.create_element(WEB_TAG_TEXTAREA) else {
        return false;
    };
    drop(ta_el.set_attribute(WEB_ATTR_READONLY, ""));
    drop(ta_el.set_attribute(WEB_ATTR_COPY_PROXY, WEB_COPY_PROXY_FLAG));
    drop(ta_el.set_attribute(WEB_ATTR_STYLE, WEB_COPY_PROXY_STYLE));
    let _: Result<bool, JsValue> = Reflect::set(
        ta_el.as_ref(),
        &JsValue::from_str(WEB_PROP_VALUE),
        &JsValue::from_str(text),
    );
    if body.append_child(&ta_el).is_err() {
        return false;
    }
    if let Ok(ta_html) = ta_el.clone().dyn_into::<HtmlElement>() {
        drop(ta_html.focus());
    }
    if let Ok(sel_val) = Reflect::get(ta_el.as_ref(), &JsValue::from_str(WEB_METHOD_SELECT))
        && let Ok(sel_fn) = sel_val.dyn_into::<Function>()
    {
        drop(sel_fn.call0(ta_el.as_ref()));
    }
    if let Ok(rng_val) = Reflect::get(
        ta_el.as_ref(),
        &JsValue::from_str(WEB_METHOD_SET_SELECTION_RANGE),
    ) && let Ok(rng_fn) = rng_val.dyn_into::<Function>()
    {
        let utf16_len: f64 = text.encode_utf16().count() as f64;
        drop(rng_fn.call2(
            ta_el.as_ref(),
            &JsValue::from_f64(0.0),
            &JsValue::from_f64(utf16_len),
        ));
    }
    let copied: bool = Reflect::get(doc.as_ref(), &JsValue::from_str(WEB_METHOD_EXEC_COMMAND))
        .ok()
        .and_then(|item_val: JsValue| item_val.dyn_into::<Function>().ok())
        .and_then(|factor_val: Function| {
            factor_val
                .call1(doc.as_ref(), &JsValue::from_str(WEB_CMD_COPY))
                .ok()
        })
        .and_then(|res: JsValue| res.as_bool())
        .unwrap_or(false);
    drop(body.remove_child(&ta_el));
    if let Some(prev) = prev_active {
        drop(prev.focus());
    }
    copied
}

/// Writes `text` to the browser clipboard using both synchronous offscreen `<textarea>` `execCommand("copy")` and async `navigator.clipboard.writeText` so copy works reliably across HTTPS, HTTP, Safari, Firefox, and Chrome.
///
/// # Arguments
///
/// - `&str` - UTF-8 text string to copy.
///
/// # Returns
///
/// - `bool` - `true` when either synchronous or async clipboard copy succeeded/dispatched.
pub(crate) fn web_write_clipboard(text: &str) -> bool {
    let Some(win) = window() else {
        return false;
    };
    let exec_ok: bool = win
        .document()
        .map(|doc: Document| web_write_clipboard_exec_command(&doc, text))
        .unwrap_or(false);
    let nav: Navigator = win.navigator();
    let mut async_ok: bool = false;
    if let Ok(clip) = Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_CLIPBOARD))
        && !clip.is_null()
        && !clip.is_undefined()
        && let Ok(write_val) = Reflect::get(&clip, &JsValue::from_str(WEB_METHOD_WRITE_TEXT))
        && let Ok(write_fn) = write_val.dyn_into::<Function>()
        && let Ok(promise_val) = write_fn.call1(&clip, &JsValue::from_str(text))
    {
        async_ok = true;
        if let Ok(catch_val) = Reflect::get(&promise_val, &JsValue::from_str(WEB_METHOD_CATCH))
            && let Ok(catch_fn) = catch_val.dyn_into::<Function>()
        {
            WEB_PROMISE_NOOP_REJECT.with(|noop: &Closure<dyn FnMut(JsValue)>| {
                let _: Result<JsValue, JsValue> =
                    catch_fn.call1(&promise_val, noop.as_ref().unchecked_ref());
            });
        }
    }
    exec_ok || async_ok
}

/// Asynchronously reads UTF-8 plain text via `navigator.clipboard.readText()` on WebAssembly, falling back to the in-process clipboard cache when browser permissions deny or lack the Clipboard API.
///
/// # Arguments
///
/// - `ClipboardReadCallback` - Callback receiving the resolved clipboard text, if any.
pub(crate) fn web_read_clipboard_async(on_ready: ClipboardReadCallback) {
    let fallback: Option<String> = read_system_clipboard();
    let Some(win) = window() else {
        on_ready(fallback);
        return;
    };
    let nav: Navigator = win.navigator();
    if let Ok(clip) = Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_CLIPBOARD))
        && !clip.is_null()
        && !clip.is_undefined()
        && let Ok(read_val) = Reflect::get(&clip, &JsValue::from_str(WEB_METHOD_READ_TEXT))
        && let Ok(read_fn) = read_val.dyn_into::<Function>()
        && let Ok(promise_val) = read_fn.call0(&clip)
        && let Ok(then_val) = Reflect::get(&promise_val, &JsValue::from_str(WEB_METHOD_THEN))
        && let Ok(then_fn) = then_val.dyn_into::<Function>()
    {
        let on_ok_cb: ClipboardReadCallback = Rc::clone(&on_ready);
        let fallback_ok: Option<String> = fallback.clone();
        let on_ok: Closure<dyn FnMut(JsValue)> = Closure::once(move |val: JsValue| {
            let resolved: Option<String> = val
                .as_string()
                .filter(|s: &String| !s.is_empty())
                .or(fallback_ok);
            on_ok_cb(resolved);
            notify_frame_needed();
        });
        let on_err_cb: ClipboardReadCallback = Rc::clone(&on_ready);
        let on_err: Closure<dyn FnMut(JsValue)> = Closure::once(move |_: JsValue| {
            on_err_cb(fallback);
            notify_frame_needed();
        });
        let _: Result<JsValue, JsValue> = then_fn.call2(
            &promise_val,
            on_ok.as_ref().unchecked_ref(),
            on_err.as_ref().unchecked_ref(),
        );
        on_ok.forget();
        on_err.forget();
        return;
    }
    on_ready(fallback);
}

/// Queries live `document.hidden` directly from the browser DOM.
///
/// # Returns
///
/// - `bool` - `true` when the page is in a background tab or minimized.
#[must_use]
fn web_query_document_hidden_live() -> bool {
    window()
        .and_then(|width_val: Window| width_val.document())
        .map(|delta_val: Document| delta_val.hidden())
        .unwrap_or(false)
}

/// Queries whether the active browser tab is currently hidden (`document.hidden`) via the event-updated cache in steady state.
///
/// # Returns
///
/// - `bool` - `true` when the page is in a background tab or minimized.
#[must_use]
pub(crate) fn web_document_hidden() -> bool {
    if WEB_SYSTEM_STATE_LISTENERS_ATTACHED.with(Cell::get)
        && let Some(cached) = WEB_CACHED_HIDDEN.with(Cell::get)
    {
        return cached;
    }
    web_query_document_hidden_live()
}

/// Queries live `navigator.onLine` directly from the browser DOM.
///
/// # Returns
///
/// - `bool` - `true` when the browser reports network availability.
#[must_use]
fn web_query_navigator_online_live() -> bool {
    window()
        .map(|width_val: Window| width_val.navigator().on_line())
        .unwrap_or(true)
}

/// Queries live browser online connectivity via `navigator.onLine` using the event-updated cache in steady state.
///
/// # Returns
///
/// - `bool` - `true` when the browser reports network availability.
#[must_use]
pub(crate) fn web_navigator_online() -> bool {
    if WEB_SYSTEM_STATE_LISTENERS_ATTACHED.with(Cell::get)
        && let Some(cached) = WEB_CACHED_ONLINE.with(Cell::get)
    {
        return cached;
    }
    web_query_navigator_online_live()
}

/// Queries live `navigator.language` directly from the browser DOM.
///
/// # Returns
///
/// - `String` - Locale identifier (fallback `"en-US"`).
#[must_use]
fn web_query_navigator_locale_live() -> String {
    window()
        .and_then(|width_val: Window| width_val.navigator().language())
        .filter(|text_value: &String| !text_value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SYSTEM_LOCALE.to_string())
}

/// Queries the browser's primary BCP-47 locale tag via `navigator.language` using the event-updated cache when attached.
///
/// # Returns
///
/// - `String` - Locale identifier (fallback `"en-US"`).
#[must_use]
pub(crate) fn web_navigator_locale() -> String {
    if WEB_SYSTEM_STATE_LISTENERS_ATTACHED.with(Cell::get) {
        let cached: Option<String> = WEB_CACHED_LOCALE.with(|cell: &RefCell<Option<String>>| {
            cell.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<String>>| guard.clone())
        });
        if let Some(locale) = cached {
            return locale;
        }
    }
    web_query_navigator_locale_live()
}

/// Checks whether the browser locale differs from `previous` with zero JS calls and zero heap allocations in steady state.
///
/// # Arguments
///
/// - `&str` - Last observed locale tag stored on `WebPlatform`.
///
/// # Returns
///
/// - `Option<String>` - `Some(next_locale)` only when the locale actually changed; `None` in steady state.
#[must_use]
pub(crate) fn web_poll_changed_locale(previous: &str) -> Option<String> {
    if WEB_SYSTEM_STATE_LISTENERS_ATTACHED.with(Cell::get) {
        return WEB_CACHED_LOCALE.with(|cell: &RefCell<Option<String>>| {
            let guard: Ref<'_, Option<String>> = cell.try_borrow().ok()?;
            let current: &str = guard.as_deref()?;
            if current == previous {
                None
            } else {
                Some(current.to_string())
            }
        });
    }
    let live: String = web_query_navigator_locale_live();
    if live == previous { None } else { Some(live) }
}

/// Parses a single CSS property value (e.g. `"0px"`, `"44px"`) from a `CSSStyleDeclaration` via `parse_css_safe_area_px`.
///
/// # Arguments
///
/// - `&JsValue` - `CSSStyleDeclaration` returned by `window.getComputedStyle(...)`.
/// - `&Function` - Bound `getPropertyValue` method.
/// - `&str` - CSS property name (`padding-*` or `--euv-safe-*`).
///
/// # Returns
///
/// - `f32` - Sanitized non-negative inset in logical CSS pixels (`0.0` when unset or zero).
#[must_use]
fn web_read_css_px_prop(style_decl: &JsValue, get_prop_fn: &Function, prop_name: &str) -> f32 {
    let Ok(raw_val) = get_prop_fn.call1(style_decl, &JsValue::from_str(prop_name)) else {
        return 0.0;
    };
    let Some(text) = raw_val.as_string() else {
        return 0.0;
    };
    parse_css_safe_area_px(&text)
}

/// Ensures a reusable zero-size hidden DOM probe element mapping `env(safe-area-inset-*)` onto real `padding-*` CSS lengths exists.
///
/// # Arguments
///
/// - `&Document` - Active browser `Document`.
///
/// # Returns
///
/// - `Option<Element>` - Mounted hidden safe-area probe element.
fn web_ensure_safe_area_probe(doc: &Document) -> Option<Element> {
    if let Some(existing) = doc.get_element_by_id(WEB_SAFE_PROBE_ID) {
        return Some(existing);
    }
    let probe: Element = doc.create_element(WEB_TAG_DIV).ok()?;
    drop(probe.set_attribute(WEB_ATTR_ID, WEB_SAFE_PROBE_ID));
    drop(probe.set_attribute(WEB_ATTR_STYLE, WEB_SAFE_PROBE_STYLE));
    let parent: Element = doc
        .body()
        .map(|blue_val: HtmlElement| blue_val.into())
        .or_else(|| doc.document_element())?;
    drop(parent.append_child(probe.as_ref()));
    Some(probe)
}

/// Atomically consumes and clears the viewport-driven safe-area dirty flag with zero JS interop in steady state.
///
/// # Returns
///
/// - `bool` - `true` when a viewport or orientation event invalidated cached safe-area insets since the previous poll.
#[must_use]
pub(crate) fn web_take_safe_area_dirty() -> bool {
    WEB_SAFE_AREA_DIRTY.with(|flag: &Cell<bool>| flag.replace(false))
}

/// Reads real browser CSS `env(safe-area-inset-*)` values via computed `padding-*` on a hidden probe, returning `0.0` whenever the browser reports no safe area.
///
/// # Returns
///
/// - `SafeAreaInsets` - Exact browser-reported safe-area insets (`0.0` on every edge without a real safe area).
#[must_use]
pub(crate) fn web_query_safe_area_insets() -> SafeAreaInsets {
    if WEB_VIEWPORT_LISTENER_ATTACHED.with(Cell::get)
        && let Some(cached) = WEB_CACHED_SAFE_AREA.with(Cell::get)
    {
        return cached;
    }
    let measured: SafeAreaInsets = web_query_safe_area_insets_live();
    let has_body: bool = window()
        .and_then(|win: Window| win.document())
        .and_then(|doc: Document| doc.body())
        .is_some();
    if has_body && WEB_VIEWPORT_LISTENER_ATTACHED.with(Cell::get) {
        WEB_CACHED_SAFE_AREA.with(|cell: &Cell<Option<SafeAreaInsets>>| cell.set(Some(measured)));
    }
    measured
}

/// Returns `true` when the browser window is running in installed PWA standalone/fullscreen/minimal-ui mode or active DOM Fullscreen.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `&Document` - Active browser document.
///
/// # Returns
///
/// - `bool` - `true` when no standard browser top toolbar separates the canvas from the physical screen top edge.
#[must_use]
fn web_is_standalone_or_fullscreen(win: &Window, doc: &Document) -> bool {
    if web_doc_has_fullscreen_element(doc) {
        return true;
    }
    for query in [
        WEB_MEDIA_DISPLAY_STANDALONE,
        WEB_MEDIA_DISPLAY_FULLSCREEN,
        WEB_MEDIA_DISPLAY_MINIMAL_UI,
    ] {
        if let Ok(Some(mql)) = win.match_media(query)
            && mql.matches()
        {
            return true;
        }
    }
    let nav: Navigator = win.navigator();
    Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_STANDALONE))
        .ok()
        .and_then(|val: JsValue| val.as_bool())
        .unwrap_or(false)
}

/// Reads the orientation-aligned physical screen CSS height from `window.screen` matching the active viewport orientation.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
/// - `f32` - Active CSS viewport width.
/// - `f32` - Active CSS viewport height.
///
/// # Returns
///
/// - `f32` - Orientation-aligned physical `window.screen` CSS axis height (`0.0` when unavailable).
#[must_use]
fn web_query_screen_axis_height(win: &Window, vp_w: f32, vp_h: f32) -> f32 {
    let Ok(scr) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_SCREEN)) else {
        return 0.0;
    };
    if scr.is_null() || scr.is_undefined() {
        return 0.0;
    }
    let sw: f32 = Reflect::get(&scr, &JsValue::from_str(WEB_PROP_WIDTH))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|val: &f64| val.is_finite() && *val >= 64.0)
        .map_or(0.0, |val: f64| val as f32);
    let sh: f32 = Reflect::get(&scr, &JsValue::from_str(WEB_PROP_HEIGHT))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .filter(|val: &f64| val.is_finite() && *val >= 64.0)
        .map_or(0.0, |val: f64| val as f32);
    if sw <= 0.0 || sh <= 0.0 {
        return 0.0;
    }
    if vp_w > vp_h { sw.min(sh) } else { sw.max(sh) }
}

/// Reads the primary `<canvas>` top offset in CSS pixels when mounted in the document.
///
/// # Arguments
///
/// - `&Document` - Active browser document.
///
/// # Returns
///
/// - `f32` - Non-negative top offset in CSS pixels (`0.0` when flush or unmounted).
#[must_use]
fn web_query_canvas_top_offset(doc: &Document) -> f32 {
    let Ok(Some(el)) = doc.query_selector(WEB_CANVAS_TAG) else {
        return 0.0;
    };
    let rect: DomRect = el.get_bounding_client_rect();
    let top: f64 = rect.top();
    if top.is_finite() && top > 0.0 {
        top as f32
    } else {
        0.0
    }
}

/// Reads a positive CSS pixel length property without the safe-area 256dp ceiling (for `max-height: 100lvh`).
///
/// # Arguments
///
/// - `&JsValue` - `CSSStyleDeclaration` returned by `window.getComputedStyle(...)`.
/// - `&Function` - Bound `getPropertyValue` method.
/// - `&str` - CSS property name.
///
/// # Returns
///
/// - `f32` - Resolved CSS pixel length (`0.0` when unset, `"none"`, or invalid).
#[must_use]
fn web_read_css_viewport_px_prop(
    style_decl: &JsValue,
    get_prop_fn: &Function,
    prop_name: &str,
) -> f32 {
    let Ok(raw_val) = get_prop_fn.call1(style_decl, &JsValue::from_str(prop_name)) else {
        return 0.0;
    };
    let Some(text) = raw_val.as_string() else {
        return 0.0;
    };
    let trimmed: &str = text.trim();
    let numeric: &str = trimmed
        .strip_suffix(CSS_SAFE_AREA_PX_SUFFIX)
        .unwrap_or(trimmed)
        .trim();
    let parsed: f32 = numeric.parse::<f32>().unwrap_or(0.0);
    if parsed.is_finite() && parsed >= 64.0 {
        parsed
    } else {
        0.0
    }
}

/// Reads live browser CSS `env(safe-area-inset-*)` values via computed `padding-*` on a hidden probe, falling back to `--euv-safe-*` custom properties and sanitizing non-obstructing top insets in normal mobile browser tabs.
///
/// # Returns
///
/// - `SafeAreaInsets` - Exact browser-reported safe-area insets (`0.0` on every edge without a real safe area).
#[must_use]
fn web_query_safe_area_insets_live() -> SafeAreaInsets {
    let Some(win) = window() else {
        return SafeAreaInsets::default();
    };
    let Some(doc): Option<Document> = win.document() else {
        return SafeAreaInsets::default();
    };
    let Ok(get_style_val) = Reflect::get(
        win.as_ref(),
        &JsValue::from_str(WEB_METHOD_GET_COMPUTED_STYLE),
    ) else {
        return SafeAreaInsets::default();
    };
    let Ok(get_style_fn) = get_style_val.dyn_into::<Function>() else {
        return SafeAreaInsets::default();
    };
    let mut probe_insets: SafeAreaInsets = SafeAreaInsets::default();
    let mut probe_lvh_px: f32 = 0.0;
    if let Some(probe) = web_ensure_safe_area_probe(&doc)
        && let Ok(style_decl) = get_style_fn.call1(win.as_ref(), probe.as_ref())
        && let Ok(get_prop_val) = Reflect::get(
            &style_decl,
            &JsValue::from_str(WEB_METHOD_GET_PROPERTY_VALUE),
        )
        && let Ok(get_prop_fn) = get_prop_val.dyn_into::<Function>()
    {
        probe_insets = SafeAreaInsets::new(
            web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_PADDING_TOP),
            web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_PADDING_RIGHT),
            web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_PADDING_BOTTOM),
            web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_PADDING_LEFT),
        );
        probe_lvh_px = web_read_css_viewport_px_prop(&style_decl, &get_prop_fn, WEB_CSS_MAX_HEIGHT);
    }
    let raw_insets: SafeAreaInsets = if probe_insets != SafeAreaInsets::default() {
        probe_insets
    } else {
        let Some(root): Option<Element> = doc.document_element() else {
            return SafeAreaInsets::default();
        };
        let Ok(style_decl) = get_style_fn.call1(win.as_ref(), root.as_ref()) else {
            return SafeAreaInsets::default();
        };
        let Ok(get_prop_val) = Reflect::get(
            &style_decl,
            &JsValue::from_str(WEB_METHOD_GET_PROPERTY_VALUE),
        ) else {
            return SafeAreaInsets::default();
        };
        let Ok(get_prop_fn) = get_prop_val.dyn_into::<Function>() else {
            return SafeAreaInsets::default();
        };
        let top: f32 = web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_SAFE_TOP);
        let right: f32 = web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_SAFE_RIGHT);
        let bottom: f32 = web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_SAFE_BOTTOM);
        let left: f32 = web_read_css_px_prop(&style_decl, &get_prop_fn, WEB_CSS_SAFE_LEFT);
        SafeAreaInsets::new(top, right, bottom, left)
    };
    let vp_geom: WebViewportCssGeometry = web_query_viewport_css_geometry(&win, &doc, 0.0, 0.0);
    let vp_w: f32 = vp_geom.get_width() as f32;
    let vp_h: f32 = (vp_geom.get_height() as f32).max(probe_lvh_px);
    let screen_axis_h: f32 = web_query_screen_axis_height(&win, vp_w, vp_h);
    let standalone_or_fs: bool = web_is_standalone_or_fullscreen(&win, &doc);
    let canvas_top: f32 = web_query_canvas_top_offset(&doc);
    sanitize_web_safe_area_insets(
        raw_insets,
        standalone_or_fs,
        vp_h,
        screen_axis_h,
        canvas_top,
    )
}

/// Checks whether the browser exposes `navigator.gpu` for WebGPU hardware acceleration.
///
/// # Returns
///
/// - `bool` - `true` when `navigator.gpu` is present and non-null.
#[must_use]
pub(crate) fn web_has_webgpu() -> bool {
    let Some(win) = window() else {
        return false;
    };
    let nav: Navigator = win.navigator();
    Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_GPU))
        .map(|val: JsValue| !val.is_undefined() && !val.is_null())
        .unwrap_or(false)
}

/// Attaches a browser `ResizeObserver` to `canvas` invoking `callback` on layout box changes without polling reflows.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Target DOM canvas element.
/// - `&Function` - JavaScript callback invoked when `canvas` resizes.
///
/// # Returns
///
/// - `Option<Object>` - Live `ResizeObserver` instance if supported by the browser.
#[must_use]
pub(crate) fn web_attach_resize_observer(
    canvas: &HtmlCanvasElement,
    callback: &Function,
) -> Option<Object> {
    let win: Window = window()?;
    let ctor_val: JsValue =
        Reflect::get(win.as_ref(), &JsValue::from_str(WEB_CTOR_RESIZE_OBSERVER)).ok()?;
    let ctor_fn: Function = ctor_val.dyn_into::<Function>().ok()?;
    let args_obj: Object = Object::new();
    let _: bool = Reflect::set(
        args_obj.as_ref(),
        &JsValue::from_str(WEB_REFLECT_ARG0_KEY),
        callback.as_ref(),
    )
    .ok()?;
    let ro_val: JsValue = Reflect::construct(&ctor_fn, &Object::values(&args_obj)).ok()?;
    let observe_val: JsValue =
        Reflect::get(&ro_val, &JsValue::from_str(WEB_METHOD_OBSERVE)).ok()?;
    let observe_fn: Function = observe_val.dyn_into::<Function>().ok()?;
    let _: JsValue = observe_fn.call1(&ro_val, canvas.as_ref()).ok()?;
    ro_val.dyn_into::<Object>().ok()
}

/// Disconnects a live browser `ResizeObserver` cleanly on window teardown.
///
/// # Arguments
///
/// - `&Object` - Active `ResizeObserver` instance.
pub(crate) fn web_disconnect_resize_observer(observer: &Object) {
    if let Ok(disc_val) = Reflect::get(observer.as_ref(), &JsValue::from_str(WEB_METHOD_DISCONNECT))
        && let Ok(disc_fn) = disc_val.dyn_into::<Function>()
    {
        drop(disc_fn.call0(observer.as_ref()));
    }
}

/// Builds the WebGL2 context options dictionary (`alpha: false`, `desynchronized: false`, `preserveDrawingBuffer: false`, `powerPreference: "high-performance"`).
///
/// Keeps `desynchronized: false` to prevent tile tearing and blocky mosaic artifacts on mobile Safari and Android Chrome.
///
/// # Returns
///
/// - `Object` - Populated JS options object for `getContext("webgl2", opts)`.
#[must_use]
fn web_gl2_context_options() -> Object {
    let opts: Object = Object::new();
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_GL_OPT_ALPHA),
        &JsValue::from_bool(false),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_GL_OPT_ANTIALIAS),
        &JsValue::from_bool(false),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_GL_OPT_DEPTH),
        &JsValue::from_bool(false),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_GL_OPT_DESYNCHRONIZED),
        &JsValue::from_bool(false),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_GL_OPT_POWER_PREF),
        &JsValue::from_str(WEB_GL_OPT_HIGH_PERFORMANCE),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_GL_OPT_PRESERVE_DRAWING),
        &JsValue::from_bool(false),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_OPT_COLOR_SPACE),
        &JsValue::from_str(WEB_COLOR_SPACE_SRGB),
    );
    opts
}

/// Builds the browser `CanvasRenderingContext2D` options object pinning the surface to calibrated `srgb`.
///
/// # Returns
///
/// - `Object` - Populated JS options object for `getContext("2d", opts)`.
#[must_use]
fn web_2d_context_options() -> Object {
    let opts: Object = Object::new();
    let _: Result<bool, JsValue> = Reflect::set(
        opts.as_ref(),
        &JsValue::from_str(WEB_OPT_COLOR_SPACE),
        &JsValue::from_str(WEB_COLOR_SPACE_SRGB),
    );
    opts
}

/// Applies canonical RGBA8 WebGL2 pixel unpack state (`UNPACK_ALIGNMENT = 4`, no flip-Y, no premultiply, no colorspace conversion) and pins calibrated sRGB drawing/unpack color spaces.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
fn web_configure_gl2_unpack_state(gl: &WebGl2RenderingContext) {
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_ALIGNMENT, 4);
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_FLIP_Y_WEBGL, 0);
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_PREMULTIPLY_ALPHA_WEBGL, 0);
    gl.pixel_storei(
        WebGl2RenderingContext::UNPACK_COLORSPACE_CONVERSION_WEBGL,
        WebGl2RenderingContext::NONE as i32,
    );
    let srgb_val: JsValue = JsValue::from_str(WEB_COLOR_SPACE_SRGB);
    let _: Result<bool, JsValue> = Reflect::set(
        gl.as_ref(),
        &JsValue::from_str(WEB_GL_PROP_DRAWING_BUFFER_COLOR_SPACE),
        &srgb_val,
    );
    let _: Result<bool, JsValue> = Reflect::set(
        gl.as_ref(),
        &JsValue::from_str(WEB_GL_PROP_UNPACK_COLOR_SPACE),
        &srgb_val,
    );
}

/// Initializes the WebGL2 direct GPU primitive `WebGlProgram` (`precision highp float`, zero CPU framebuffer upload) on `gl`.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
///
/// # Returns
///
/// - `Option<WebGl2DirectPipeline>` - Compiled direct primitive program and uniform locations.
fn web_init_gl2_direct_pipeline(gl: &WebGl2RenderingContext) -> Option<WebGl2DirectPipeline> {
    let prog: WebGlProgram =
        web_compile_gl2_program(gl, WEB_GL2_DIRECT_VERT_SHADER, WEB_GL2_DIRECT_FRAG_SHADER)?;
    let view_loc: Option<WebGlUniformLocation> =
        gl.get_uniform_location(&prog, WEB_GL2_UNIFORM_VIEW);
    let rect_loc: Option<WebGlUniformLocation> =
        gl.get_uniform_location(&prog, WEB_GL2_DIRECT_UNIFORM_RECT);
    let color_loc: Option<WebGlUniformLocation> =
        gl.get_uniform_location(&prog, WEB_GL2_DIRECT_UNIFORM_COLOR);
    Some(WebGl2DirectPipeline {
        program: prog,
        view_loc,
        rect_loc,
        color_loc,
    })
}

/// Queries `GL_MAX_TEXTURE_SIZE` and `GL_MAX_RENDERBUFFER_SIZE` once when creating a WebGL2 context so hot frames never stall the GPU pipeline.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
///
/// # Returns
///
/// - `u32` - Supported maximum 2D texture and renderbuffer edge length in physical pixels.
#[must_use]
fn web_query_gl2_max_texture_size(gl: &WebGl2RenderingContext) -> u32 {
    let max_tex: u32 = gl
        .get_parameter(WebGl2RenderingContext::MAX_TEXTURE_SIZE)
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .map(|val: f64| val.max(1024.0) as u32)
        .unwrap_or(WEB_TILED_BLIT_CHUNK_DIM);
    let max_rb: u32 = gl
        .get_parameter(WebGl2RenderingContext::MAX_RENDERBUFFER_SIZE)
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .map(|val: f64| val.max(1024.0) as u32)
        .unwrap_or(max_tex);
    max_tex.min(max_rb).max(1024)
}

/// Probes whether `navigator.gpu` WebGPU capability is exposed in the current browser context.
///
/// # Arguments
///
/// - `&Window` - Active browser window.
///
/// # Returns
///
/// - `bool` - `true` when `navigator.gpu` is defined and non-null.
#[must_use]
fn web_probe_webgpu_available(win: &Window) -> bool {
    let nav: Navigator = win.navigator();
    Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_GPU))
        .ok()
        .map(|val: JsValue| !val.is_null() && !val.is_undefined())
        .unwrap_or(false)
}

/// Creates a 2D WebGL2 texture seeded with a `1x1` transparent texel and `LINEAR`/`CLAMP_TO_EDGE` sampling.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `i32` - Internal WebGL2 sized format (`R8` or `RGBA8`).
/// - `u32` - Pixel upload format (`RED` or `RGBA`).
/// - `&[u8]` - Initial `1x1` pixel payload.
///
/// # Returns
///
/// - `Option<WebGlTexture>` - Allocated typed WebGL2 texture handle.
fn web_create_gl2_seeded_texture(
    gl: &WebGl2RenderingContext,
    internal_format: i32,
    upload_format: u32,
    seed_pixel: &[u8],
) -> Option<WebGlTexture> {
    let tex: WebGlTexture = gl.create_texture()?;
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&tex));
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MIN_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MAG_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_S,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_T,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_ALIGNMENT, 1);
    // SAFETY: `seed_pixel` stays valid and immovable for the synchronous `texImage2D` call.
    let view: Uint8Array = unsafe { Uint8Array::view(seed_pixel) };
    let _: Result<(), JsValue> = gl
        .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
            WebGl2RenderingContext::TEXTURE_2D,
            0,
            internal_format,
            1,
            1,
            0,
            upload_format,
            WebGl2RenderingContext::UNSIGNED_BYTE,
            Some(view.as_ref()),
        );
    Some(tex)
}

/// Initializes the WebGL2 64-byte instanced uber-shader pipeline (`draw_arrays_instanced`) using `webgl2_compile_ui_program` and `gles3_ui_instance_attribs`.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 rendering context.
///
/// # Returns
///
/// - `Option<WebGl2InstancedPipeline>` - Ready-to-draw instanced pipeline with persistent VAO, `GL_STREAM_DRAW` instance VBO, and 4 texture slots.
fn web_init_gl2_instanced_pipeline(gl: &WebGl2RenderingContext) -> Option<WebGl2InstancedPipeline> {
    let program: WebGlProgram = webgl2_compile_ui_program(gl)?;
    let linked: bool = gl
        .get_program_parameter(&program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false);
    if !linked {
        return None;
    }
    let vao: WebGlVertexArrayObject = gl.create_vertex_array()?;
    let quad_vbo: WebGlBuffer = gl.create_buffer()?;
    let instance_vbo: WebGlBuffer = gl.create_buffer()?;
    gl.bind_vertex_array(Some(&vao));
    gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&quad_vbo));
    // SAFETY: `WEB_GL2_UNIT_QUAD_VERTS` is a `'static` `[f32; 12]` (48 bytes) read synchronously by WebGL2.
    let quad_bytes: &[u8] = unsafe {
        from_raw_parts(
            WEB_GL2_UNIT_QUAD_VERTS.as_ptr().cast::<u8>(),
            size_of::<[f32; 12]>(),
        )
    };
    // SAFETY: `quad_bytes` lives in static WASM memory for the synchronous `bufferData` upload.
    let quad_view: Uint8Array = unsafe { Uint8Array::view(quad_bytes) };
    gl.buffer_data_with_array_buffer_view(
        WebGl2RenderingContext::ARRAY_BUFFER,
        quad_view.as_ref(),
        WebGl2RenderingContext::STATIC_DRAW,
    );
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer_with_i32(0, 2, WebGl2RenderingContext::FLOAT, false, 8, 0);
    gl.vertex_attrib_divisor(0, 0);
    gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&instance_vbo));
    gl.buffer_data_with_i32(
        WebGl2RenderingContext::ARRAY_BUFFER,
        WEB_GL2_INITIAL_INSTANCE_VBO_BYTES as i32,
        WebGl2RenderingContext::STREAM_DRAW,
    );
    let attribs: [Gles3InstanceAttribSpec; 5] = gles3_ui_instance_attribs();
    for spec in attribs.iter() {
        gl.enable_vertex_attrib_array(spec.get_location());
        if spec.get_is_integer() {
            gl.vertex_attrib_i_pointer_with_i32(
                spec.get_location(),
                spec.get_components(),
                WebGl2RenderingContext::UNSIGNED_INT,
                spec.get_stride(),
                spec.get_byte_offset() as i32,
            );
        } else {
            gl.vertex_attrib_pointer_with_i32(
                spec.get_location(),
                spec.get_components(),
                WebGl2RenderingContext::FLOAT,
                false,
                spec.get_stride(),
                spec.get_byte_offset() as i32,
            );
        }
        gl.vertex_attrib_divisor(spec.get_location(), 1);
    }
    gl.bind_vertex_array(None);
    gl.use_program(Some(&program));
    if let Some(loc) = gl.get_uniform_location(&program, WEB_GL2_UBER_UNIFORM_GLYPH_R8) {
        gl.uniform1i(Some(&loc), 0);
    }
    if let Some(loc) = gl.get_uniform_location(&program, WEB_GL2_UBER_UNIFORM_GLYPH_RGBA8) {
        gl.uniform1i(Some(&loc), 1);
    }
    if let Some(loc) = gl.get_uniform_location(&program, WEB_GL2_UBER_UNIFORM_IMAGE_TEX) {
        gl.uniform1i(Some(&loc), 2);
    }
    if let Some(loc) = gl.get_uniform_location(&program, WEB_GL2_UBER_UNIFORM_EXTERNAL_TEX) {
        gl.uniform1i(Some(&loc), 3);
    }
    let viewport_loc: Option<WebGlUniformLocation> =
        gl.get_uniform_location(&program, WEB_GL2_UBER_UNIFORM_VIEWPORT);
    let scroll_loc: Option<WebGlUniformLocation> =
        gl.get_uniform_location(&program, WEB_GL2_UBER_UNIFORM_SCROLL);
    let tile_origin_loc: Option<WebGlUniformLocation> =
        gl.get_uniform_location(&program, WEB_GL2_UBER_UNIFORM_TILE_ORIGIN);
    let blur_program: Option<WebGlProgram> = web_compile_gl2_program(
        gl,
        GLSL_ES3_BACKDROP_BLUR_VERTEX_SHADER,
        GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER,
    );
    let (blur_texel_loc, blur_offset_loc, blur_mode_loc, blur_clip_uv_loc): (
        Option<WebGlUniformLocation>,
        Option<WebGlUniformLocation>,
        Option<WebGlUniformLocation>,
        Option<WebGlUniformLocation>,
    ) = if let Some(bprog) = blur_program.as_ref() {
        gl.use_program(Some(bprog));
        if let Some(loc) = gl.get_uniform_location(bprog, WEB_GL2_BLUR_UNIFORM_TEX) {
            gl.uniform1i(Some(&loc), 0);
        }
        (
            gl.get_uniform_location(bprog, WEB_GL2_BLUR_UNIFORM_TEXEL),
            gl.get_uniform_location(bprog, WEB_GL2_BLUR_UNIFORM_OFFSET),
            gl.get_uniform_location(bprog, WEB_GL2_BLUR_UNIFORM_MODE),
            gl.get_uniform_location(bprog, GPU_BLUR_UNIFORM_CLIP_UV_STR),
        )
    } else {
        (None, None, None, None)
    };
    gl.use_program(Some(&program));
    let zero_r8: [u8; 1] = [0];
    let zero_rgba8: [u8; 4] = [0, 0, 0, 0];
    gl.active_texture(WebGl2RenderingContext::TEXTURE0);
    let glyph_r8_tex: Option<WebGlTexture> = web_create_gl2_seeded_texture(
        gl,
        WebGl2RenderingContext::R8 as i32,
        WebGl2RenderingContext::RED,
        &zero_r8,
    );
    gl.active_texture(WebGl2RenderingContext::TEXTURE1);
    let glyph_rgba8_tex: Option<WebGlTexture> = web_create_gl2_seeded_texture(
        gl,
        WebGl2RenderingContext::RGBA8 as i32,
        WebGl2RenderingContext::RGBA,
        &zero_rgba8,
    );
    gl.active_texture(WebGl2RenderingContext::TEXTURE2);
    let image_atlas_tex: Option<WebGlTexture> = web_create_gl2_seeded_texture(
        gl,
        WebGl2RenderingContext::RGBA8 as i32,
        WebGl2RenderingContext::RGBA,
        &zero_rgba8,
    );
    gl.active_texture(WebGl2RenderingContext::TEXTURE3);
    let external_tex: Option<WebGlTexture> = web_create_gl2_seeded_texture(
        gl,
        WebGl2RenderingContext::RGBA8 as i32,
        WebGl2RenderingContext::RGBA,
        &zero_rgba8,
    );
    let max_tex_dim: u32 = web_query_gl2_max_texture_size(gl);
    Some(WebGl2InstancedPipeline {
        program,
        vao,
        instance_vbo,
        instance_vbo_cap_bytes: WEB_GL2_INITIAL_INSTANCE_VBO_BYTES,
        instance_vbo_base_off: 0,
        instance_scratch: Vec::new(),
        batch_ranges_scratch: Vec::new(),
        viewport_loc,
        scroll_loc,
        tile_origin_loc,
        glyph_r8_tex,
        glyph_r8_w: 1,
        glyph_r8_h: 1,
        glyph_rgba8_tex,
        image_atlas_tex,
        image_atlas_w: 1,
        image_atlas_h: 1,
        external_tex,
        max_tex_dim,
        blur_program,
        blur_texel_loc,
        blur_offset_loc,
        blur_mode_loc,
        blur_clip_uv_loc,
        blur_scene_fbo: None,
        blur_scene_tex: None,
        blur_half_fbo: None,
        blur_half_tex: None,
        blur_full_fbo: None,
        blur_full_tex: None,
        blur_dims: (0, 0),
        scene_gl: None,
        synced_glyph_r8_rev: 0,
        synced_image_rgba8_rev: 0,
    })
}

/// Initializes a `highp` fullscreen triangle `WebGlProgram`, resident RGBA8 texture handle, and `u_view` uniform location on `gl`.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
///
/// # Returns
///
/// - `Option<WebGl2BlitPipeline>` - Compiled blit program, allocated WebGL2 texture object, and `u_view` uniform location.
fn web_init_gl2_blit_pipeline(gl: &WebGl2RenderingContext) -> Option<WebGl2BlitPipeline> {
    let prog: WebGlProgram =
        web_compile_gl2_program(gl, WEB_GL2_BLIT_VERT_SHADER, WEB_GL2_BLIT_FRAG_SHADER)?;
    gl.use_program(Some(&prog));
    if let Some(loc) = gl.get_uniform_location(&prog, WEB_GL2_UNIFORM_TEX) {
        gl.uniform1i(Some(&loc), 0);
    }
    let view_loc: Option<WebGlUniformLocation> =
        gl.get_uniform_location(&prog, WEB_GL2_UNIFORM_VIEW);
    web_configure_gl2_unpack_state(gl);
    let texture: Option<WebGlTexture> = gl.create_texture();
    if let Some(tex) = texture.as_ref() {
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(tex));
        gl.tex_parameteri(
            WebGl2RenderingContext::TEXTURE_2D,
            WebGl2RenderingContext::TEXTURE_MIN_FILTER,
            WebGl2RenderingContext::LINEAR as i32,
        );
        gl.tex_parameteri(
            WebGl2RenderingContext::TEXTURE_2D,
            WebGl2RenderingContext::TEXTURE_MAG_FILTER,
            WebGl2RenderingContext::LINEAR as i32,
        );
        gl.tex_parameteri(
            WebGl2RenderingContext::TEXTURE_2D,
            WebGl2RenderingContext::TEXTURE_WRAP_S,
            WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
        );
        gl.tex_parameteri(
            WebGl2RenderingContext::TEXTURE_2D,
            WebGl2RenderingContext::TEXTURE_WRAP_T,
            WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
        );
    }
    let max_tex_dim: u32 = web_query_gl2_max_texture_size(gl);
    Some(WebGl2BlitPipeline {
        program: prog,
        texture,
        view_loc,
        max_tex_dim,
    })
}

/// Invokes a zero-argument DOM method that may return a JS `Promise`, swallowing rejections so browser consoles stay clean.
///
/// # Arguments
///
/// - `&JsValue` - Target DOM receiver (`Element` or `Document`).
/// - `&str` - Method property name to invoke.
///
/// # Returns
///
/// - `bool` - `true` when the method existed on `target` and was invoked.
fn web_invoke_promise_method(target: &JsValue, method: &str) -> bool {
    let Ok(func_val) = Reflect::get(target, &JsValue::from_str(method)) else {
        return false;
    };
    let Ok(func) = func_val.dyn_into::<Function>() else {
        return false;
    };
    if let Ok(ret) = func.call0(target)
        && let Ok(promise) = ret.dyn_into::<Promise>()
    {
        WEB_PROMISE_NOOP_REJECT.with(|callback_fn: &Closure<dyn FnMut(JsValue)>| {
            let _: Promise = promise.catch(callback_fn);
        });
    }
    true
}

/// Returns `true` when the browser document currently has a standard or WebKit-prefixed fullscreen element active.
///
/// # Arguments
///
/// - `&Document` - Active browser DOM document.
///
/// # Returns
///
/// - `bool` - `true` while browser fullscreen is active.
#[must_use]
fn web_doc_has_fullscreen_element(doc: &Document) -> bool {
    if doc.fullscreen_element().is_some() {
        return true;
    }
    Reflect::get(
        doc.as_ref(),
        &JsValue::from_str(WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT),
    )
    .ok()
    .map(|item_val: JsValue| !item_val.is_null() && !item_val.is_undefined())
    .unwrap_or(false)
}

/// Requests or exits browser Fullscreen API cleanly on `document.documentElement` with Safari WebKit fallback.
///
/// # Arguments
///
/// - `bool` - `true` to enter fullscreen; `false` to exit fullscreen.
pub(crate) fn web_set_fullscreen(enabled: bool) {
    let Some(doc) = window().and_then(|width_val: Window| width_val.document()) else {
        return;
    };
    let is_fs: bool = web_doc_has_fullscreen_element(&doc);
    if enabled {
        if !is_fs
            && let Some(root) = doc.document_element()
            && !web_invoke_promise_method(root.as_ref(), WEB_METHOD_REQUEST_FULLSCREEN)
        {
            let _: bool =
                web_invoke_promise_method(root.as_ref(), WEB_METHOD_WEBKIT_REQUEST_FULLSCREEN);
        }
    } else if is_fs && !web_invoke_promise_method(doc.as_ref(), WEB_METHOD_EXIT_FULLSCREEN) {
        let _: bool = web_invoke_promise_method(doc.as_ref(), WEB_METHOD_WEBKIT_EXIT_FULLSCREEN);
    }
}

/// Injects an idempotent `<style id="euv-web-reset">` stylesheet into `<head>` to disable browser tap-highlight blue overlays and focus outlines.
///
/// # Arguments
///
/// - `&Document` - Active browser DOM document.
fn web_ensure_reset_stylesheet(doc: &Document) {
    if doc.get_element_by_id(WEB_RESET_STYLE_ID).is_some() {
        return;
    }
    let Ok(style_el) = doc.create_element(WEB_STYLE_TAG) else {
        return;
    };
    drop(style_el.set_attribute(WEB_ATTR_ID, WEB_RESET_STYLE_ID));
    style_el.set_text_content(Some(WEB_RESET_STYLE_CSS));
    if let Ok(Some(head)) = doc.query_selector(WEB_HEAD_SELECTOR) {
        drop(head.append_child(&style_el));
    } else if let Some(root) = doc.document_element() {
        drop(root.append_child(&style_el));
    }
}

/// Attaches non-leaking `webglcontextlost` (with `preventDefault()`) and `webglcontextrestored` DOM listeners onto `canvas` so browser GPU resets recover cleanly without blanking or console error storms.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - WebGL2-backed canvas element.
///
/// # Returns
///
/// - `WebGl2ContextListeners` - Shared `(lost, restored)` flags and retained DOM listener handles.
pub(crate) fn web_attach_gl2_context_listeners(
    canvas: &HtmlCanvasElement,
) -> WebGl2ContextListeners {
    let lost_flag: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let restored_flag: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let lost_on_lost: Rc<Cell<bool>> = Rc::clone(&lost_flag);
    let restored_on_lost: Rc<Cell<bool>> = Rc::clone(&restored_flag);
    let on_lost: WebDomEventListener =
        Rc::new(Closure::wrap(Box::new(move |ui_event: web_sys::Event| {
            ui_event.prevent_default();
            lost_on_lost.set(true);
            restored_on_lost.set(false);
            notify_frame_needed();
        }) as Box<dyn FnMut(web_sys::Event)>));
    let lost_on_restored: Rc<Cell<bool>> = Rc::clone(&lost_flag);
    let restored_on_restored: Rc<Cell<bool>> = Rc::clone(&restored_flag);
    let on_restored: WebDomEventListener =
        Rc::new(Closure::wrap(Box::new(move |_ev: web_sys::Event| {
            lost_on_restored.set(false);
            restored_on_restored.set(true);
            notify_frame_needed();
        }) as Box<dyn FnMut(web_sys::Event)>));
    let lost_attached: bool = canvas
        .add_event_listener_with_callback(
            WEB_EVENT_GL_CONTEXT_LOST,
            on_lost.as_ref().as_ref().unchecked_ref(),
        )
        .is_ok();
    let restored_attached: bool = canvas
        .add_event_listener_with_callback(
            WEB_EVENT_GL_CONTEXT_RESTORED,
            on_restored.as_ref().as_ref().unchecked_ref(),
        )
        .is_ok();
    WebGl2ContextListeners {
        lost: lost_flag,
        restored: restored_flag,
        lost_listener: lost_attached.then_some(on_lost),
        restored_listener: restored_attached.then_some(on_restored),
    }
}

/// Detaches previously attached `webglcontextlost` and `webglcontextrestored` listeners from `canvas` before DOM removal.
///
/// # Arguments
///
/// - `&HtmlCanvasElement` - Canvas element being torn down.
/// - `Option<&WebDomEventListener>` - Retained `webglcontextlost` listener handle.
/// - `Option<&WebDomEventListener>` - Retained `webglcontextrestored` listener handle.
pub(crate) fn web_detach_gl2_context_listeners(
    canvas: &HtmlCanvasElement,
    lost_cb: Option<&WebDomEventListener>,
    restored_cb: Option<&WebDomEventListener>,
) {
    if let Some(cb) = lost_cb {
        drop(canvas.remove_event_listener_with_callback(
            WEB_EVENT_GL_CONTEXT_LOST,
            cb.as_ref().as_ref().unchecked_ref(),
        ));
    }
    if let Some(cb) = restored_cb {
        drop(canvas.remove_event_listener_with_callback(
            WEB_EVENT_GL_CONTEXT_RESTORED,
            cb.as_ref().as_ref().unchecked_ref(),
        ));
    }
}

/// Checks live WebGL2 context health on `rec`, skipping GPU work while lost and rebuilding all WebGL2 shaders, VAOs, VBOs, textures, and atlas revisions cleanly after `webglcontextrestored`.
///
/// # Arguments
///
/// - `&mut WebWindowRecord` - Active browser window record.
///
/// # Returns
///
/// - `WebGl2ContextHealth` - `Ready`, `Lost`, or `Restored`.
pub(crate) fn web_reconcile_gl2_context(rec: &mut WebWindowRecord) -> WebGl2ContextHealth {
    let Some(gl) = rec.gl2.as_ref().cloned() else {
        return WebGl2ContextHealth::Ready;
    };
    if rec.gl2_context_lost.get() || gl.is_context_lost() {
        rec.gl2_context_lost.set(true);
        return WebGl2ContextHealth::Lost;
    }
    if !rec.gl2_context_restored.replace(false) {
        return WebGl2ContextHealth::Ready;
    }
    let gl2_instanced: Option<WebGl2InstancedPipeline> = web_init_gl2_instanced_pipeline(&gl);
    let direct: Option<WebGl2DirectPipeline> = web_init_gl2_direct_pipeline(&gl);
    let (direct_prog, direct_view, direct_rect, direct_color): (
        Option<WebGlProgram>,
        Option<WebGlUniformLocation>,
        Option<WebGlUniformLocation>,
        Option<WebGlUniformLocation>,
    ) = match direct {
        Some(delta_val) => (
            Some(delta_val.program),
            delta_val.view_loc,
            delta_val.rect_loc,
            delta_val.color_loc,
        ),
        None => (None, None, None, None),
    };
    let blit: Option<WebGl2BlitPipeline> = web_init_gl2_blit_pipeline(&gl);
    let (blit_prog, blit_tex, blit_view, max_tex_dim): (
        Option<WebGlProgram>,
        Option<WebGlTexture>,
        Option<WebGlUniformLocation>,
        u32,
    ) = match blit {
        Some(point_val) => (
            Some(point_val.program),
            point_val.texture,
            point_val.view_loc,
            point_val.max_tex_dim,
        ),
        None => (None, None, None, web_query_gl2_max_texture_size(&gl)),
    };
    rec.gl2_instanced = gl2_instanced;
    rec.gl2_direct_program = direct_prog;
    rec.gl2_direct_view_loc = direct_view;
    rec.gl2_direct_rect_loc = direct_rect;
    rec.gl2_direct_color_loc = direct_color;
    rec.gl2_program = blit_prog;
    rec.gl2_texture = blit_tex;
    rec.gl2_view_loc = blit_view;
    rec.set_gl2_max_tex_dim(max_tex_dim);
    rec.set_gl2_tex_width(0);
    rec.set_gl2_tex_height(0);
    let restored_glyph_rev: u64 = u64::from(rec.cached_glyph_r8_atlas.is_some());
    let restored_image_rev: u64 = u64::from(rec.cached_image_rgba8_atlas.is_some());
    rec.set_cached_glyph_r8_rev(restored_glyph_rev);
    rec.set_cached_image_rgba8_rev(restored_image_rev);
    for tile in rec.tiled_canvases.drain(..) {
        tile.canvas.remove();
    }
    rec.set_active_tile_grid((0, 0));
    let _: u64 = World3D::notify_gpu_context_restored();
    notify_frame_needed();
    WebGl2ContextHealth::Restored
}

/// Creates or reuses the mounted `HTMLCanvasElement`, preferring WebGPU / WebGL2 hardware contexts and locking `"2d"` only if GPU contexts fail or `RenderMode::Software` is explicitly requested.
///
/// # Arguments
///
/// - `&WindowConfig` - Declarative window configuration.
/// - `f32` - Browser device pixel ratio.
/// - `bool` - `true` when an existing DOM `<canvas>` may be reused to prevent duplicate stacked canvases.
///
/// # Returns
///
/// - `Result<WebCanvasSurface, PlatformError>` - Mounted canvas and active WebGPU, WebGL2, or 2D context.
pub(crate) fn web_create_canvas(
    config: &WindowConfig,
    dpr: f32,
    reuse_existing: bool,
) -> Result<WebCanvasSurface, PlatformError> {
    let win: Window = window()
        .ok_or_else(|| PlatformError::InitializationFailed(ERR_WEB_WINDOW_MISSING.to_string()))?;
    let doc: Document = win
        .document()
        .ok_or_else(|| PlatformError::InitializationFailed(ERR_WEB_WINDOW_MISSING.to_string()))?;
    doc.set_title(config.get_title());
    web_ensure_reset_stylesheet(&doc);
    let mut existing_canvas: Option<HtmlCanvasElement> = None;
    if reuse_existing
        && let Ok(Some(found)) = doc.query_selector(WEB_CANVAS_TAG)
        && let Ok(existing) = found.dyn_into::<HtmlCanvasElement>()
    {
        existing_canvas = Some(existing);
    }
    let (canvas, needs_append): (HtmlCanvasElement, bool) = match existing_canvas {
        Some(existing) => (existing, false),
        None => {
            let el: Element = doc.create_element(WEB_CANVAS_TAG).map_err(|_: JsValue| {
                PlatformError::InitializationFailed(ERR_WEB_CANVAS_CREATE.to_string())
            })?;
            let created: HtmlCanvasElement =
                el.dyn_into::<HtmlCanvasElement>().map_err(|_: Element| {
                    PlatformError::InitializationFailed(ERR_WEB_CANVAS_CREATE.to_string())
                })?;
            (created, true)
        }
    };
    let geom: WebViewportCssGeometry = web_query_viewport_css_geometry(
        &win,
        &doc,
        config.get_width() as f64,
        config.get_height() as f64,
    );
    let win_w: f64 = geom.get_width();
    let win_h: f64 = geom.get_height();
    let safe_dpr: f64 = f64::from(dpr.clamp(WEB_DPR_MIN, WEB_DPR_MAX));
    let phys_w: u32 = (win_w * safe_dpr)
        .round()
        .clamp(1.0, WEB_CANVAS_MAX_PHYS_DIM) as u32;
    let phys_h: u32 = (win_h * safe_dpr)
        .round()
        .clamp(1.0, WEB_CANVAS_MAX_PHYS_DIM) as u32;
    canvas.set_width(phys_w);
    canvas.set_height(phys_h);
    let css_style: String = web_format_canvas_style(geom, WEB_CURSOR_DEFAULT);
    drop(canvas.set_attribute(WEB_ATTR_STYLE, &css_style));
    drop(canvas.set_attribute(WEB_ATTR_CANVAS_ROLE, WEB_CANVAS_ROLE_ACTIVE));
    drop(canvas.set_attribute(WEB_ATTR_TABINDEX, WEB_ATTR_TABINDEX_ZERO));
    if let Some(body) = doc.body() {
        drop(body.set_attribute(WEB_ATTR_STYLE, WEB_BODY_STYLE));
        if needs_append {
            drop(body.append_child(&canvas));
        }
    }
    let render_mode: RenderMode = config.get_render().get_mode();
    let prefer_direct: bool = config.get_render().get_direct_gpu_present();
    let webgpu_available: bool = web_probe_webgpu_available(&win);
    if render_mode != RenderMode::Software {
        let gl_opts: Object = web_gl2_context_options();
        if let Ok(Some(raw_gl)) =
            canvas.get_context_with_context_options(WEB_CONTEXT_WEBGL2, gl_opts.as_ref())
            && let Ok(gl2) = raw_gl.dyn_into::<WebGl2RenderingContext>()
        {
            let gl2_instanced: Option<WebGl2InstancedPipeline> =
                web_init_gl2_instanced_pipeline(&gl2);
            let direct: Option<WebGl2DirectPipeline> = web_init_gl2_direct_pipeline(&gl2);
            let (
                gl2_direct_program,
                gl2_direct_view_loc,
                gl2_direct_rect_loc,
                gl2_direct_color_loc,
            ): (
                Option<WebGlProgram>,
                Option<WebGlUniformLocation>,
                Option<WebGlUniformLocation>,
                Option<WebGlUniformLocation>,
            ) = match direct {
                Some(delta_val) => (
                    Some(delta_val.program),
                    delta_val.view_loc,
                    delta_val.rect_loc,
                    delta_val.color_loc,
                ),
                None => (None, None, None, None),
            };
            let pipeline: Option<WebGl2BlitPipeline> = web_init_gl2_blit_pipeline(&gl2);
            let (gl2_program, gl2_texture, gl2_view_loc, gl2_max_tex_dim): (
                Option<WebGlProgram>,
                Option<WebGlTexture>,
                Option<WebGlUniformLocation>,
                u32,
            ) = match pipeline {
                Some(point_val) => (
                    Some(point_val.program),
                    point_val.texture,
                    point_val.view_loc,
                    point_val.max_tex_dim,
                ),
                None => (None, None, None, web_query_gl2_max_texture_size(&gl2)),
            };
            let has_any_gl2_pipeline: bool =
                gl2_instanced.is_some() || gl2_direct_program.is_some() || gl2_program.is_some();
            if has_any_gl2_pipeline {
                let pres_mode: WebPresentationMode = if prefer_direct && gl2_instanced.is_some() {
                    WebPresentationMode::GpuDirect
                } else {
                    WebPresentationMode::GpuUpload
                };
                let WebGl2ContextListeners {
                    lost: gl2_context_lost,
                    restored: gl2_context_restored,
                    lost_listener: gl2_lost_listener,
                    restored_listener: gl2_restored_listener,
                } = web_attach_gl2_context_listeners(&canvas);
                return Ok(WebCanvasSurface {
                    canvas,
                    context_kind: WebCanvasContextKind::WebGl2,
                    presentation_mode: pres_mode,
                    webgpu_available,
                    gl2: Some(gl2),
                    gl2_instanced,
                    gl2_direct_program,
                    gl2_direct_view_loc,
                    gl2_direct_rect_loc,
                    gl2_direct_color_loc,
                    gl2_program,
                    gl2_texture,
                    gl2_view_loc,
                    gl2_max_tex_dim,
                    gl2_context_lost,
                    gl2_context_restored,
                    gl2_lost_listener,
                    gl2_restored_listener,
                    ctx2d: None,
                });
            }
            console::warn_1(&JsValue::from_str(WARN_WEB_GL2_FALLBACK_2D));
            let replacement_el: Element =
                doc.create_element(WEB_CANVAS_TAG).map_err(|_: JsValue| {
                    PlatformError::InitializationFailed(ERR_WEB_CANVAS_CREATE.to_string())
                })?;
            let replacement: HtmlCanvasElement = replacement_el
                .dyn_into::<HtmlCanvasElement>()
                .map_err(|_: Element| {
                    PlatformError::InitializationFailed(ERR_WEB_CANVAS_CREATE.to_string())
                })?;
            replacement.set_width(phys_w);
            replacement.set_height(phys_h);
            drop(replacement.set_attribute(WEB_ATTR_STYLE, &css_style));
            drop(replacement.set_attribute(WEB_ATTR_CANVAS_ROLE, WEB_CANVAS_ROLE_ACTIVE));
            drop(replacement.set_attribute(WEB_ATTR_TABINDEX, WEB_ATTR_TABINDEX_ZERO));
            if let Some(parent) = canvas.parent_node() {
                drop(parent.replace_child(&replacement, &canvas));
            } else if let Some(body) = doc.body() {
                drop(body.append_child(&replacement));
            }
            let opts_2d_fb: Object = web_2d_context_options();
            let raw_ctx_fb: Object = replacement
                .get_context_with_context_options(WEB_CONTEXT_2D, opts_2d_fb.as_ref())
                .ok()
                .flatten()
                .or_else(|| replacement.get_context(WEB_CONTEXT_2D).ok().flatten())
                .ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_WEB_CONTEXT_2D_MISSING.to_string())
                })?;
            let ctx2d_fb: CanvasRenderingContext2d = raw_ctx_fb
                .dyn_into::<CanvasRenderingContext2d>()
                .map_err(|_: Object| {
                    PlatformError::SurfaceError(ERR_WEB_CONTEXT_2D_MISSING.to_string())
                })?;
            return Ok(WebCanvasSurface {
                canvas: replacement,
                context_kind: WebCanvasContextKind::Canvas2d,
                presentation_mode: WebPresentationMode::Software,
                webgpu_available,
                gl2: None,
                gl2_instanced: None,
                gl2_direct_program: None,
                gl2_direct_view_loc: None,
                gl2_direct_rect_loc: None,
                gl2_direct_color_loc: None,
                gl2_program: None,
                gl2_texture: None,
                gl2_view_loc: None,
                gl2_max_tex_dim: WEB_TILED_BLIT_CHUNK_DIM,
                gl2_context_lost: Rc::new(Cell::new(false)),
                gl2_context_restored: Rc::new(Cell::new(false)),
                gl2_lost_listener: None,
                gl2_restored_listener: None,
                ctx2d: Some(ctx2d_fb),
            });
        }
    }
    let opts_2d: Object = web_2d_context_options();
    let raw_ctx: Object = canvas
        .get_context_with_context_options(WEB_CONTEXT_2D, opts_2d.as_ref())
        .ok()
        .flatten()
        .or_else(|| canvas.get_context(WEB_CONTEXT_2D).ok().flatten())
        .ok_or_else(|| PlatformError::SurfaceError(ERR_WEB_CONTEXT_2D_MISSING.to_string()))?;
    let ctx2d: CanvasRenderingContext2d = raw_ctx
        .dyn_into::<CanvasRenderingContext2d>()
        .map_err(|_: Object| PlatformError::SurfaceError(ERR_WEB_CONTEXT_2D_MISSING.to_string()))?;
    Ok(WebCanvasSurface {
        canvas,
        context_kind: WebCanvasContextKind::Canvas2d,
        presentation_mode: WebPresentationMode::Software,
        webgpu_available,
        gl2: None,
        gl2_instanced: None,
        gl2_direct_program: None,
        gl2_direct_view_loc: None,
        gl2_direct_rect_loc: None,
        gl2_direct_color_loc: None,
        gl2_program: None,
        gl2_texture: None,
        gl2_view_loc: None,
        gl2_max_tex_dim: WEB_TILED_BLIT_CHUNK_DIM,
        gl2_context_lost: Rc::new(Cell::new(false)),
        gl2_context_restored: Rc::new(Cell::new(false)),
        gl2_lost_listener: None,
        gl2_restored_listener: None,
        ctx2d: Some(ctx2d),
    })
}

/// Creates a brand-new independent sibling `<canvas>` mounted hidden inside `parent_el` (or `document.body`) for a single locked context family (`WebGl2` or `Canvas2d`).
///
/// NEVER calls `getContext("2d")` and `getContext("webgl2")` on the same `<canvas>`.
///
/// # Arguments
///
/// - `Option<&Element>` - Parent container holding the active `<canvas>` (`None` falls back to `document.body`).
/// - `WebPresentationMode` - Candidate presentation mode determining the locked context family.
/// - `u32` - Physical canvas width in pixels.
/// - `u32` - Physical canvas height in pixels.
///
/// # Returns
///
/// - `Result<WebCanvasSurface, PlatformError>` - Hidden standby `<canvas>` initialized with its independent context.
pub(crate) fn web_create_independent_standby_canvas(
    parent_el: Option<&Element>,
    target_mode: WebPresentationMode,
    phys_w: u32,
    phys_h: u32,
) -> Result<WebCanvasSurface, PlatformError> {
    let win: Window = window()
        .ok_or_else(|| PlatformError::InitializationFailed(ERR_WEB_WINDOW_MISSING.to_string()))?;
    let doc: Document = win
        .document()
        .ok_or_else(|| PlatformError::InitializationFailed(ERR_WEB_WINDOW_MISSING.to_string()))?;
    let el: Element = doc.create_element(WEB_CANVAS_TAG).map_err(|_: JsValue| {
        PlatformError::InitializationFailed(ERR_WEB_CANVAS_CREATE.to_string())
    })?;
    let canvas: HtmlCanvasElement = el.dyn_into::<HtmlCanvasElement>().map_err(|_: Element| {
        PlatformError::InitializationFailed(ERR_WEB_CANVAS_CREATE.to_string())
    })?;
    canvas.set_width(phys_w.max(1));
    canvas.set_height(phys_h.max(1));
    drop(canvas.set_attribute(WEB_ATTR_STYLE, WEB_STANDBY_CANVAS_STYLE));
    drop(canvas.set_attribute(WEB_ATTR_CANVAS_ROLE, WEB_CANVAS_ROLE_STANDBY));
    drop(canvas.set_attribute(WEB_ATTR_TABINDEX, WEB_ATTR_TABINDEX_ZERO));
    if let Some(container) = parent_el {
        drop(container.append_child(&canvas));
    } else if let Some(body) = doc.body() {
        drop(body.append_child(&canvas));
    }
    match target_mode {
        WebPresentationMode::GpuDirect | WebPresentationMode::GpuUpload => {
            let gl_opts: Object = web_gl2_context_options();
            let raw_gl: Object = canvas
                .get_context_with_context_options(WEB_CONTEXT_WEBGL2, gl_opts.as_ref())
                .map_err(|_: JsValue| {
                    canvas.remove();
                    PlatformError::SurfaceError(ERR_WEB_GL2_CONTEXT_MISSING.to_string())
                })?
                .ok_or_else(|| {
                    canvas.remove();
                    PlatformError::SurfaceError(ERR_WEB_GL2_CONTEXT_MISSING.to_string())
                })?;
            let gl2: WebGl2RenderingContext =
                raw_gl
                    .dyn_into::<WebGl2RenderingContext>()
                    .map_err(|_: Object| {
                        canvas.remove();
                        PlatformError::SurfaceError(ERR_WEB_GL2_CONTEXT_MISSING.to_string())
                    })?;
            let gl2_instanced: Option<WebGl2InstancedPipeline> =
                web_init_gl2_instanced_pipeline(&gl2);
            let direct: Option<WebGl2DirectPipeline> = web_init_gl2_direct_pipeline(&gl2);
            let (
                gl2_direct_program,
                gl2_direct_view_loc,
                gl2_direct_rect_loc,
                gl2_direct_color_loc,
            ): (
                Option<WebGlProgram>,
                Option<WebGlUniformLocation>,
                Option<WebGlUniformLocation>,
                Option<WebGlUniformLocation>,
            ) = match direct {
                Some(delta_val) => (
                    Some(delta_val.program),
                    delta_val.view_loc,
                    delta_val.rect_loc,
                    delta_val.color_loc,
                ),
                None => (None, None, None, None),
            };
            let pipeline: Option<WebGl2BlitPipeline> = web_init_gl2_blit_pipeline(&gl2);
            let (gl2_program, gl2_texture, gl2_view_loc, gl2_max_tex_dim): (
                Option<WebGlProgram>,
                Option<WebGlTexture>,
                Option<WebGlUniformLocation>,
                u32,
            ) = match pipeline {
                Some(point_val) => (
                    Some(point_val.program),
                    point_val.texture,
                    point_val.view_loc,
                    point_val.max_tex_dim,
                ),
                None => (None, None, None, web_query_gl2_max_texture_size(&gl2)),
            };
            if target_mode == WebPresentationMode::GpuDirect
                && gl2_instanced.is_none()
                && gl2_direct_program.is_none()
            {
                canvas.remove();
                return Err(PlatformError::SurfaceError(
                    ERR_WEB_GL2_DIRECT_MISSING.to_string(),
                ));
            }
            if target_mode == WebPresentationMode::GpuUpload && gl2_program.is_none() {
                canvas.remove();
                return Err(PlatformError::SurfaceError(
                    ERR_WEB_GL2_CONTEXT_MISSING.to_string(),
                ));
            }
            let WebGl2ContextListeners {
                lost: gl2_context_lost,
                restored: gl2_context_restored,
                lost_listener: gl2_lost_listener,
                restored_listener: gl2_restored_listener,
            } = web_attach_gl2_context_listeners(&canvas);
            Ok(WebCanvasSurface {
                canvas,
                context_kind: WebCanvasContextKind::WebGl2,
                presentation_mode: target_mode,
                webgpu_available: web_probe_webgpu_available(&win),
                gl2: Some(gl2),
                gl2_instanced,
                gl2_direct_program,
                gl2_direct_view_loc,
                gl2_direct_rect_loc,
                gl2_direct_color_loc,
                gl2_program,
                gl2_texture,
                gl2_view_loc,
                gl2_max_tex_dim,
                gl2_context_lost,
                gl2_context_restored,
                gl2_lost_listener,
                gl2_restored_listener,
                ctx2d: None,
            })
        }
        WebPresentationMode::Software => {
            let opts_2d: Object = web_2d_context_options();
            let raw_ctx: Object = canvas
                .get_context_with_context_options(WEB_CONTEXT_2D, opts_2d.as_ref())
                .ok()
                .flatten()
                .or_else(|| canvas.get_context(WEB_CONTEXT_2D).ok().flatten())
                .ok_or_else(|| {
                    canvas.remove();
                    PlatformError::SurfaceError(ERR_WEB_CONTEXT_2D_MISSING.to_string())
                })?;
            let ctx2d: CanvasRenderingContext2d = raw_ctx
                .dyn_into::<CanvasRenderingContext2d>()
                .map_err(|_: Object| {
                    canvas.remove();
                    PlatformError::SurfaceError(ERR_WEB_CONTEXT_2D_MISSING.to_string())
                })?;
            Ok(WebCanvasSurface {
                canvas,
                context_kind: WebCanvasContextKind::Canvas2d,
                presentation_mode: WebPresentationMode::Software,
                webgpu_available: web_probe_webgpu_available(&win),
                gl2: None,
                gl2_instanced: None,
                gl2_direct_program: None,
                gl2_direct_view_loc: None,
                gl2_direct_rect_loc: None,
                gl2_direct_color_loc: None,
                gl2_program: None,
                gl2_texture: None,
                gl2_view_loc: None,
                gl2_max_tex_dim: WEB_TILED_BLIT_CHUNK_DIM,
                gl2_context_lost: Rc::new(Cell::new(false)),
                gl2_context_restored: Rc::new(Cell::new(false)),
                gl2_lost_listener: None,
                gl2_restored_listener: None,
                ctx2d: Some(ctx2d),
            })
        }
    }
}

/// Returns whether every primitive in `batches` is an unrounded flat rectangle supported by the direct WebGL2 quad shader.
///
/// # Arguments
///
/// - `&[GpuBatch]` - Ordered GPU primitive draw batches.
///
/// # Returns
///
/// - `bool` - `true` when all primitives are unrounded flat rects supported by the direct WebGL2 quad shader.
#[must_use]
pub(crate) fn web_batches_support_gl2_direct(batches: &[GpuBatch]) -> bool {
    for batch_entry in batches.iter() {
        for primitive_item in batch_entry.get_primitives().iter() {
            if primitive_item.prim_kind() != PrimKind::RoundedRect
                || primitive_item.get_radii_border() != [0, 0, 0, 0]
                || primitive_item.get_extra_param() != 0
            {
                return false;
            }
        }
    }
    true
}

/// Draws axis-aligned flat color GPU batches directly through the minimal WebGL2 quad shader.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&WebGlProgram` - Direct quad shader program.
/// - `&WebGl2DirectUniforms<'_>` - Viewport, rect, and color uniform locations.
/// - `(u32, u32)` - Physical canvas `(width, height)`.
/// - `Color` - Frame clear color.
/// - `&[GpuBatch]` - GPU batches validated by `web_batches_support_gl2_direct`.
///
/// # Returns
///
/// - `u32` - Count of GPU primitives drawn directly on WebGL2.
pub(crate) fn web_draw_gl2_direct_batches(
    gl: &WebGl2RenderingContext,
    program: &WebGlProgram,
    uniform_locs: &WebGl2DirectUniforms<'_>,
    surface_dims: (u32, u32),
    clear_color: Color,
    batches: &[GpuBatch],
) -> u32 {
    let view_loc: Option<&WebGlUniformLocation> = uniform_locs.view_loc;
    let rect_loc: Option<&WebGlUniformLocation> = uniform_locs.rect_loc;
    let color_loc: Option<&WebGlUniformLocation> = uniform_locs.color_loc;
    let (width, height): (u32, u32) = surface_dims;
    let draw_w: i32 = width.max(1) as i32;
    let draw_h: i32 = height.max(1) as i32;
    gl.viewport(0, 0, draw_w, draw_h);
    gl.enable(WebGl2RenderingContext::BLEND);
    gl.blend_func(
        WebGl2RenderingContext::SRC_ALPHA,
        WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
    );
    gl.clear_color(
        f32::from(clear_color.get_red()) / 255.0,
        f32::from(clear_color.get_green()) / 255.0,
        f32::from(clear_color.get_blue()) / 255.0,
        f32::from(clear_color.get_alpha()) / 255.0,
    );
    gl.clear(WebGl2RenderingContext::COLOR_BUFFER_BIT);
    gl.use_program(Some(program));
    if let Some(loc) = view_loc {
        gl.uniform2f(Some(loc), draw_w as f32, draw_h as f32);
    }
    let mut drawn: u32 = 0;
    for batch in batches.iter() {
        for prim in batch.get_primitives().iter() {
            let rect: [f32; 4] = prim.get_rect();
            let packed: u32 = prim.get_color_rgba();
            let red_val: f32 = f32::from((packed & 0xFF) as u8) / 255.0;
            let green_val: f32 = f32::from(((packed >> 8) & 0xFF) as u8) / 255.0;
            let blue_val: f32 = f32::from(((packed >> 16) & 0xFF) as u8) / 255.0;
            let alpha_val: f32 = f32::from(((packed >> 24) & 0xFF) as u8) / 255.0;
            if let Some(loc) = rect_loc {
                gl.uniform4f(Some(loc), rect[0], rect[1], rect[2], rect[3]);
            }
            if let Some(loc) = color_loc {
                gl.uniform4f(Some(loc), red_val, green_val, blue_val, alpha_val);
            }
            gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 6);
            drawn = drawn.saturating_add(1);
        }
    }
    drawn
}

/// Uploads dirty sub-rectangles (or full texture on dimension change) for an R8 glyph or RGBA8 image atlas onto a WebGL2 texture unit.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `Option<&WebGlTexture>` - Target resident WebGL2 texture handle.
/// - `(u32, i32, u32, i32, usize)` - `(texture_unit, internal_format, format, unpack_alignment, bytes_per_pixel)` descriptor.
/// - `(&mut u32, &mut u32)` - Tracked resident `(width, height)` updated on full reallocation.
/// - `&DirectGpuAtlasUpload` - Backing atlas payload.
/// - `&[PixelDirtyRect]` - Dirty sub-rectangles pending incremental upload.
fn web_sync_gl2_atlas_texture(
    gl: &WebGl2RenderingContext,
    tex_opt: Option<&WebGlTexture>,
    fmt_desc: (u32, i32, u32, i32, usize),
    cached_dims: (&mut u32, &mut u32),
    atlas: &DirectGpuAtlasUpload,
    dirty_rects: &[PixelDirtyRect],
) {
    let (tex_unit, internal_fmt, pixel_fmt, align, bpp): (u32, i32, u32, i32, usize) = fmt_desc;
    let (cached_w, cached_h): (&mut u32, &mut u32) = cached_dims;
    let atlas_w: u32 = atlas.get_width();
    let atlas_h: u32 = atlas.get_height();
    let pixels: &[u8] = atlas.get_pixels().as_slice();
    let required: usize = (atlas_w as usize)
        .saturating_mul(atlas_h as usize)
        .saturating_mul(bpp);
    if atlas_w == 0 || atlas_h == 0 || pixels.len() < required {
        return;
    }
    let Some(tex) = tex_opt else {
        return;
    };
    gl.active_texture(tex_unit);
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(tex));
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_ALIGNMENT, align);
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_FLIP_Y_WEBGL, 0);
    let dims_changed: bool = *cached_w != atlas_w || *cached_h != atlas_h;
    if dims_changed || dirty_rects.is_empty() {
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_ROW_LENGTH, 0);
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_PIXELS, 0);
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_ROWS, 0);
        // SAFETY: `pixels` stays valid in WASM linear memory for synchronous `texImage2D` upload.
        let view: Uint8Array = unsafe { Uint8Array::view(pixels) };
        let _: Result<(), JsValue> = gl
            .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
                WebGl2RenderingContext::TEXTURE_2D,
                0,
                internal_fmt,
                atlas_w as i32,
                atlas_h as i32,
                0,
                pixel_fmt,
                WebGl2RenderingContext::UNSIGNED_BYTE,
                Some(view.as_ref()),
            );
        *cached_w = atlas_w;
        *cached_h = atlas_h;
        return;
    }
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_ROW_LENGTH, atlas_w as i32);
    // SAFETY: `pixels` stays valid in WASM linear memory for synchronous `texSubImage2D` upload.
    let view: Uint8Array = unsafe { Uint8Array::view(pixels) };
    for dirty in dirty_rects.iter() {
        let rx: u32 = dirty.get_x().min(atlas_w);
        let ry: u32 = dirty.get_y().min(atlas_h);
        let rw: u32 = dirty.get_width().min(atlas_w.saturating_sub(rx));
        let rh: u32 = dirty.get_height().min(atlas_h.saturating_sub(ry));
        if rw == 0 || rh == 0 {
            continue;
        }
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_PIXELS, rx as i32);
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_ROWS, ry as i32);
        let _: Result<(), JsValue> = gl
            .tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_array_buffer_view(
                WebGl2RenderingContext::TEXTURE_2D,
                0,
                rx as i32,
                ry as i32,
                rw as i32,
                rh as i32,
                pixel_fmt,
                WebGl2RenderingContext::UNSIGNED_BYTE,
                Some(view.as_ref()),
            );
    }
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_ROW_LENGTH, 0);
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_PIXELS, 0);
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_ROWS, 0);
}

/// Compiles and links a WebGL2 vertex + fragment shader pair, returning `None` on compile or link failure.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&str` - GLSL ES 3.00 vertex shader source.
/// - `&str` - GLSL ES 3.00 fragment shader source.
///
/// # Returns
///
/// - `Option<WebGlProgram>` - Linked `WebGlProgram` ready for binding.
fn web_compile_gl2_program(
    gl: &WebGl2RenderingContext,
    vs_src: &str,
    fs_src: &str,
) -> Option<WebGlProgram> {
    let vs: WebGlShader = gl.create_shader(WebGl2RenderingContext::VERTEX_SHADER)?;
    gl.shader_source(&vs, vs_src);
    gl.compile_shader(&vs);
    if !gl
        .get_shader_parameter(&vs, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        let log: String = gl.get_shader_info_log(&vs).unwrap_or_default();
        console::error_1(&JsValue::from_str(&format!(
            "euv WebGL2 vertex shader compile failed: {log}"
        )));
        gl.delete_shader(Some(&vs));
        return None;
    }
    let fs: WebGlShader = gl.create_shader(WebGl2RenderingContext::FRAGMENT_SHADER)?;
    gl.shader_source(&fs, fs_src);
    gl.compile_shader(&fs);
    if !gl
        .get_shader_parameter(&fs, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        let log: String = gl.get_shader_info_log(&fs).unwrap_or_default();
        console::error_1(&JsValue::from_str(&format!(
            "euv WebGL2 fragment shader compile failed: {log}"
        )));
        gl.delete_shader(Some(&vs));
        gl.delete_shader(Some(&fs));
        return None;
    }
    let prog: WebGlProgram = gl.create_program()?;
    gl.attach_shader(&prog, &vs);
    gl.attach_shader(&prog, &fs);
    gl.link_program(&prog);
    gl.delete_shader(Some(&vs));
    gl.delete_shader(Some(&fs));
    if !gl
        .get_program_parameter(&prog, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        let log: String = gl.get_program_info_log(&prog).unwrap_or_default();
        console::error_1(&JsValue::from_str(&format!(
            "euv WebGL2 program link failed: {log}"
        )));
        gl.delete_program(Some(&prog));
        return None;
    }
    Some(prog)
}

/// Allocates a linear-filtered `RGBA8` WebGL2 texture and attaches it to a new `WebGlFramebuffer` sized `(width, height)`.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `u32` - Target width in physical pixels.
/// - `u32` - Target height in physical pixels.
///
/// # Returns
///
/// - `Option<(WebGlFramebuffer, WebGlTexture)>` - Ready offscreen color FBO and backing texture.
fn web_create_gl2_fbo_target(
    gl: &WebGl2RenderingContext,
    width: u32,
    height: u32,
) -> Option<(WebGlFramebuffer, WebGlTexture)> {
    let fbo: WebGlFramebuffer = gl.create_framebuffer()?;
    let tex: WebGlTexture = gl.create_texture()?;
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&tex));
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MIN_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MAG_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_S,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_T,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    let _: Result<(), JsValue> = gl
        .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
            WebGl2RenderingContext::TEXTURE_2D,
            0,
            WebGl2RenderingContext::RGBA8 as i32,
            width.max(1) as i32,
            height.max(1) as i32,
            0,
            WebGl2RenderingContext::RGBA,
            WebGl2RenderingContext::UNSIGNED_BYTE,
            None,
        );
    gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(&fbo));
    gl.framebuffer_texture_2d(
        WebGl2RenderingContext::FRAMEBUFFER,
        WebGl2RenderingContext::COLOR_ATTACHMENT0,
        WebGl2RenderingContext::TEXTURE_2D,
        Some(&tex),
        0,
    );
    gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
    Some((fbo, tex))
}

/// Ensures the 3 Dual-Kawase blur FBO targets (`scene`, `half`, `full`) exist and match `(width, height)`.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&mut WebGl2InstancedPipeline` - Instanced pipeline holding resident blur FBOs.
/// - `u32` - Surface width in physical pixels.
/// - `u32` - Surface height in physical pixels.
///
/// # Returns
///
/// - `bool` - `true` when all 3 blur FBO targets are allocated and ready.
fn web_ensure_gl2_blur_targets(
    gl: &WebGl2RenderingContext,
    pipe: &mut WebGl2InstancedPipeline,
    width: u32,
    height: u32,
) -> bool {
    let w: u32 = width.max(1);
    let h: u32 = height.max(1);
    if pipe.blur_dims == (w, h)
        && pipe.blur_scene_fbo.is_some()
        && pipe.blur_half_fbo.is_some()
        && pipe.blur_full_fbo.is_some()
    {
        return true;
    }
    if let Some(fbo) = pipe.blur_scene_fbo.take() {
        gl.delete_framebuffer(Some(&fbo));
    }
    if let Some(tex) = pipe.blur_scene_tex.take() {
        gl.delete_texture(Some(&tex));
    }
    if let Some(fbo) = pipe.blur_half_fbo.take() {
        gl.delete_framebuffer(Some(&fbo));
    }
    if let Some(tex) = pipe.blur_half_tex.take() {
        gl.delete_texture(Some(&tex));
    }
    if let Some(fbo) = pipe.blur_full_fbo.take() {
        gl.delete_framebuffer(Some(&fbo));
    }
    if let Some(tex) = pipe.blur_full_tex.take() {
        gl.delete_texture(Some(&tex));
    }
    let hw: u32 = (w / 2).max(1);
    let hh: u32 = (h / 2).max(1);
    let (Some((sfbo, stex)), Some((hfbo, htex)), Some((ffbo, ftex))) = (
        web_create_gl2_fbo_target(gl, w, h),
        web_create_gl2_fbo_target(gl, hw, hh),
        web_create_gl2_fbo_target(gl, w, h),
    ) else {
        pipe.blur_dims = (0, 0);
        return false;
    };
    pipe.blur_scene_fbo = Some(sfbo);
    pipe.blur_scene_tex = Some(stex);
    pipe.blur_half_fbo = Some(hfbo);
    pipe.blur_half_tex = Some(htex);
    pipe.blur_full_fbo = Some(ffbo);
    pipe.blur_full_tex = Some(ftex);
    pipe.blur_dims = (w, h);
    true
}

/// Lazily initializes the shared WebGL2 offscreen scene framebuffer and wake texture without eagerly compiling unused pass shaders.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
///
/// # Returns
///
/// - `Option<WebGl2ScenePipeline>` - Initialized offscreen scene pipeline shell with per-pass lazy shader compilation.
fn web_init_gl2_scene_pipeline(gl: &WebGl2RenderingContext) -> Option<WebGl2ScenePipeline> {
    let (scene_fbo, scene_color_tex): (WebGlFramebuffer, WebGlTexture) =
        web_create_gl2_fbo_target(gl, 64, 64)?;
    let scene_depth_rbo: WebGlRenderbuffer = gl.create_renderbuffer()?;
    gl.bind_renderbuffer(WebGl2RenderingContext::RENDERBUFFER, Some(&scene_depth_rbo));
    gl.renderbuffer_storage(
        WebGl2RenderingContext::RENDERBUFFER,
        WebGl2RenderingContext::DEPTH_COMPONENT24,
        64,
        64,
    );
    gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(&scene_fbo));
    gl.framebuffer_renderbuffer(
        WebGl2RenderingContext::FRAMEBUFFER,
        WebGl2RenderingContext::DEPTH_ATTACHMENT,
        WebGl2RenderingContext::RENDERBUFFER,
        Some(&scene_depth_rbo),
    );
    gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
    let max_samples: i32 = gl
        .get_parameter(WebGl2RenderingContext::MAX_SAMPLES)
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .map(|val: f64| val as i32)
        .unwrap_or(0);
    let target_samples: i32 = if max_samples >= 4 {
        4
    } else if max_samples >= 2 {
        2
    } else {
        0
    };
    let mut scene_msaa_fbo: Option<WebGlFramebuffer> = None;
    let mut scene_msaa_color_rbo: Option<WebGlRenderbuffer> = None;
    let mut scene_msaa_depth_rbo: Option<WebGlRenderbuffer> = None;
    let mut scene_msaa_samples: i32 = 0;
    let mut scene_msaa_dims: (u32, u32) = (0, 0);
    if target_samples > 0
        && let (Some(mfbo), Some(mcol), Some(mdep)) = (
            gl.create_framebuffer(),
            gl.create_renderbuffer(),
            gl.create_renderbuffer(),
        )
    {
        gl.bind_renderbuffer(WebGl2RenderingContext::RENDERBUFFER, Some(&mcol));
        gl.renderbuffer_storage_multisample(
            WebGl2RenderingContext::RENDERBUFFER,
            target_samples,
            WebGl2RenderingContext::RGBA8,
            64,
            64,
        );
        gl.bind_renderbuffer(WebGl2RenderingContext::RENDERBUFFER, Some(&mdep));
        gl.renderbuffer_storage_multisample(
            WebGl2RenderingContext::RENDERBUFFER,
            target_samples,
            WebGl2RenderingContext::DEPTH_COMPONENT24,
            64,
            64,
        );
        gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(&mfbo));
        gl.framebuffer_renderbuffer(
            WebGl2RenderingContext::FRAMEBUFFER,
            WebGl2RenderingContext::COLOR_ATTACHMENT0,
            WebGl2RenderingContext::RENDERBUFFER,
            Some(&mcol),
        );
        gl.framebuffer_renderbuffer(
            WebGl2RenderingContext::FRAMEBUFFER,
            WebGl2RenderingContext::DEPTH_ATTACHMENT,
            WebGl2RenderingContext::RENDERBUFFER,
            Some(&mdep),
        );
        let status: u32 = gl.check_framebuffer_status(WebGl2RenderingContext::FRAMEBUFFER);
        gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
        if status == WebGl2RenderingContext::FRAMEBUFFER_COMPLETE {
            scene_msaa_fbo = Some(mfbo);
            scene_msaa_color_rbo = Some(mcol);
            scene_msaa_depth_rbo = Some(mdep);
            scene_msaa_samples = target_samples;
            scene_msaa_dims = (64, 64);
        } else {
            gl.delete_framebuffer(Some(&mfbo));
            gl.delete_renderbuffer(Some(&mcol));
            gl.delete_renderbuffer(Some(&mdep));
        }
    }
    let wake_tex: WebGlTexture = gl.create_texture()?;
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&wake_tex));
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MIN_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MAG_FILTER,
        WebGl2RenderingContext::LINEAR as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_S,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_T,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    Some(WebGl2ScenePipeline {
        scene_fbo,
        scene_color_tex,
        scene_depth_rbo,
        scene_dims: (64, 64),
        scene_msaa_fbo,
        scene_msaa_color_rbo,
        scene_msaa_depth_rbo,
        scene_msaa_samples,
        scene_msaa_dims,
        wake_tex,
        wake_dims: (0, 0),
        ocean: None,
        ocean_init_failed: false,
        world3d: None,
        world3d_init_failed: false,
        pbr: None,
    })
}

/// Lazily compiles and caches the WebGL2 Ocean + Origami Boat shader programs and VAO/VBO state on first `OceanFluid` pass.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 rendering context.
/// - `&mut WebGl2ScenePipeline` - Scene pipeline container owning lazy pass slots.
///
/// # Returns
///
/// - `bool` - `true` when `scene.ocean` is compiled and ready for rendering.
fn web_ensure_gl2_ocean_resources(
    gl_ctx: &WebGl2RenderingContext,
    scene_pipe: &mut WebGl2ScenePipeline,
) -> bool {
    if scene_pipe.ocean.is_some() {
        return true;
    }
    if scene_pipe.ocean_init_failed {
        return false;
    }
    let Some(ocean_program) = web_compile_gl2_program(
        gl_ctx,
        GLSL_ES3_SCENE_FULLSCREEN_VERT,
        GLSL_ES3_SCENE_OCEAN_FRAG,
    ) else {
        scene_pipe.ocean_init_failed = true;
        return false;
    };
    gl_ctx.use_program(Some(&ocean_program));
    if let Some(wake_loc) =
        gl_ctx.get_uniform_location(&ocean_program, WEB_GL2_SCENE_UNIFORM_WAKE_TEX)
    {
        gl_ctx.uniform1i(Some(&wake_loc), 0);
    }
    let ocean_time_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&ocean_program, WEB_GL2_SCENE_UNIFORM_OCEAN_TIME);
    let ocean_roll_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&ocean_program, WEB_GL2_SCENE_UNIFORM_OCEAN_ROLL);
    let ocean_sun_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&ocean_program, WEB_GL2_SCENE_UNIFORM_OCEAN_SUN);
    let Some(boat_program) =
        web_compile_gl2_program(gl_ctx, GLSL_ES3_SCENE_BOAT_VERT, GLSL_ES3_SCENE_BOAT_FRAG)
    else {
        scene_pipe.ocean_init_failed = true;
        return false;
    };
    let (Some(boat_vao), Some(boat_vbo)): (Option<WebGlVertexArrayObject>, Option<WebGlBuffer>) =
        (gl_ctx.create_vertex_array(), gl_ctx.create_buffer())
    else {
        scene_pipe.ocean_init_failed = true;
        return false;
    };
    gl_ctx.bind_vertex_array(Some(&boat_vao));
    gl_ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&boat_vbo));
    gl_ctx.enable_vertex_attrib_array(0);
    gl_ctx.vertex_attrib_pointer_with_i32(0, 4, WebGl2RenderingContext::FLOAT, false, 32, 0);
    gl_ctx.enable_vertex_attrib_array(1);
    gl_ctx.vertex_attrib_pointer_with_i32(1, 4, WebGl2RenderingContext::FLOAT, false, 32, 16);
    gl_ctx.bind_vertex_array(None);
    scene_pipe.ocean = Some(WebGl2OceanResources {
        ocean_program,
        ocean_time_loc,
        ocean_roll_loc,
        ocean_sun_loc,
        boat_program,
        boat_vao,
        boat_vbo,
        boat_vbo_cap: 0,
    });
    true
}

/// Lazily compiles and caches the WebGL2 Instanced 3D Open-World sky and mesh shader programs on first `World3d` pass.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 rendering context.
/// - `&mut WebGl2ScenePipeline` - Scene pipeline container owning lazy pass slots.
///
/// # Returns
///
/// - `bool` - `true` when `scene.world3d` is compiled and ready for rendering.
fn web_ensure_gl2_world3d_resources(
    gl_ctx: &WebGl2RenderingContext,
    scene_pipe: &mut WebGl2ScenePipeline,
) -> bool {
    if scene_pipe.world3d.is_some() {
        return true;
    }
    if scene_pipe.world3d_init_failed {
        return false;
    }
    let Some(sky3d_program) = web_compile_gl2_program(
        gl_ctx,
        GLSL_ES3_SCENE_FULLSCREEN_VERT,
        GLSL_ES3_SCENE_3D_SKY_FRAG,
    ) else {
        scene_pipe.world3d_init_failed = true;
        return false;
    };
    let sky3d_vp_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&sky3d_program, WEB_GL2_SCENE_UNIFORM_VIEW_PROJ);
    let sky3d_cam_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&sky3d_program, WEB_GL2_SCENE_UNIFORM_CAM_POS);
    let sky3d_sun_dir_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&sky3d_program, WEB_GL2_SCENE_UNIFORM_SUN_FOG);
    let sky3d_sun_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&sky3d_program, WEB_GL2_SCENE_UNIFORM_SUN_COL);
    let sky3d_hor_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&sky3d_program, WEB_GL2_SCENE_UNIFORM_SKY_HOR);
    let sky3d_zen_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&sky3d_program, WEB_GL2_SCENE_UNIFORM_SKY_ZEN);
    let Some(mesh3d_program) = web_compile_gl2_program(
        gl_ctx,
        GLSL_ES3_SCENE_3D_MESH_VERT,
        GLSL_ES3_SCENE_3D_MESH_FRAG,
    ) else {
        scene_pipe.world3d_init_failed = true;
        return false;
    };
    let mesh3d_vp_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&mesh3d_program, WEB_GL2_SCENE_UNIFORM_VIEW_PROJ);
    let mesh3d_cam_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&mesh3d_program, WEB_GL2_SCENE_UNIFORM_CAM_POS);
    let mesh3d_sun_fog_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&mesh3d_program, WEB_GL2_SCENE_UNIFORM_SUN_FOG);
    let mesh3d_sun_col_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&mesh3d_program, WEB_GL2_SCENE_UNIFORM_SUN_COL);
    let mesh3d_hor_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&mesh3d_program, WEB_GL2_SCENE_UNIFORM_SKY_HOR);
    let mesh3d_zen_loc: Option<WebGlUniformLocation> =
        gl_ctx.get_uniform_location(&mesh3d_program, WEB_GL2_SCENE_UNIFORM_SKY_ZEN);
    let (Some(mesh3d_vao), Some(mesh3d_vert_vbo), Some(mesh3d_inst_vbo)): (
        Option<WebGlVertexArrayObject>,
        Option<WebGlBuffer>,
        Option<WebGlBuffer>,
    ) = (
        gl_ctx.create_vertex_array(),
        gl_ctx.create_buffer(),
        gl_ctx.create_buffer(),
    ) else {
        scene_pipe.world3d_init_failed = true;
        return false;
    };
    gl_ctx.bind_vertex_array(Some(&mesh3d_vao));
    gl_ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&mesh3d_vert_vbo));
    for attr_idx in 0u32..3u32 {
        gl_ctx.enable_vertex_attrib_array(attr_idx);
        gl_ctx.vertex_attrib_pointer_with_i32(
            attr_idx,
            4,
            WebGl2RenderingContext::FLOAT,
            false,
            48,
            (attr_idx * 16) as i32,
        );
        gl_ctx.vertex_attrib_divisor(attr_idx, 0);
    }
    gl_ctx.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&mesh3d_inst_vbo));
    for slot_idx in 0u32..6u32 {
        let attr_loc: u32 = 3 + slot_idx;
        gl_ctx.enable_vertex_attrib_array(attr_loc);
        gl_ctx.vertex_attrib_pointer_with_i32(
            attr_loc,
            4,
            WebGl2RenderingContext::FLOAT,
            false,
            96,
            (slot_idx * 16) as i32,
        );
        gl_ctx.vertex_attrib_divisor(attr_loc, 1);
    }
    gl_ctx.bind_vertex_array(None);
    scene_pipe.world3d = Some(WebGl2World3dResources {
        sky3d_program,
        sky3d_vp_loc,
        sky3d_cam_loc,
        sky3d_sun_dir_loc,
        sky3d_sun_loc,
        sky3d_hor_loc,
        sky3d_zen_loc,
        mesh3d_program,
        mesh3d_vp_loc,
        mesh3d_cam_loc,
        mesh3d_sun_fog_loc,
        mesh3d_sun_col_loc,
        mesh3d_hor_loc,
        mesh3d_zen_loc,
        mesh3d_vao,
        mesh3d_vert_vbo,
        mesh3d_vert_rev: 0,
        mesh3d_vert_cap: 0,
        mesh3d_inst_vbo,
        mesh3d_inst_cap: 0,
        mesh3d_inst_base_off: 0,
    });
    true
}

/// Begins compiling and linking a WebGL2 shader program without forcing a synchronous link stall when `KHR_parallel_shader_compile` is supported.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&str` - GLSL ES 3.00 vertex shader source.
/// - `&str` - GLSL ES 3.00 fragment shader source.
///
/// # Returns
///
/// - `Option<WebGlProgram>` - Linked or in-flight linking WebGL2 program object.
fn web_start_gl2_program_async(
    gl: &WebGl2RenderingContext,
    vert_src: &str,
    frag_src: &str,
) -> Option<WebGlProgram> {
    let vs: WebGlShader = gl.create_shader(WebGl2RenderingContext::VERTEX_SHADER)?;
    gl.shader_source(&vs, vert_src);
    gl.compile_shader(&vs);
    let fs: WebGlShader = gl.create_shader(WebGl2RenderingContext::FRAGMENT_SHADER)?;
    gl.shader_source(&fs, frag_src);
    gl.compile_shader(&fs);
    let prog: WebGlProgram = gl.create_program()?;
    gl.attach_shader(&prog, &vs);
    gl.attach_shader(&prog, &fs);
    gl.link_program(&prog);
    gl.delete_shader(Some(&vs));
    gl.delete_shader(Some(&fs));
    Some(prog)
}

/// Creates a nearest-filtered `RGBA32F` WebGL2 data texture initialized to `1x1` zeroed texel.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
///
/// # Returns
///
/// - `Option<WebGlTexture>` - Ready `RGBA32F` data texture.
fn web_create_gl2_data_tex(gl: &WebGl2RenderingContext) -> Option<WebGlTexture> {
    let tex: WebGlTexture = gl.create_texture()?;
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&tex));
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MIN_FILTER,
        WebGl2RenderingContext::NEAREST as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_MAG_FILTER,
        WebGl2RenderingContext::NEAREST as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_S,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    gl.tex_parameteri(
        WebGl2RenderingContext::TEXTURE_2D,
        WebGl2RenderingContext::TEXTURE_WRAP_T,
        WebGl2RenderingContext::CLAMP_TO_EDGE as i32,
    );
    let _: Result<(), JsValue> = gl
        .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
            WebGl2RenderingContext::TEXTURE_2D,
            0,
            WebGl2RenderingContext::RGBA32F as i32,
            1,
            1,
            0,
            WebGl2RenderingContext::RGBA,
            WebGl2RenderingContext::FLOAT,
            None,
        );
    Some(tex)
}

/// Uploads packed `f32` slices into a WebGL2 `RGBA32F` data texture via `PIXEL_UNPACK_BUFFER` with zero `gl.getError()`.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&WebGlBuffer` - Scratch `PIXEL_UNPACK_BUFFER` handle.
/// - `&WebGlTexture` - Destination `RGBA32F` data texture.
/// - `i32` - Texture width in texels (`>= 1`).
/// - `i32` - Texture height in texels (`>= 1`).
/// - `&[f32]` - Packed `RGBA32F` float slice (`len >= width * height * 4`).
fn web_upload_gl2_rgba32f_tex(
    gl: &WebGl2RenderingContext,
    pbo: &WebGlBuffer,
    tex: &WebGlTexture,
    width: i32,
    height: i32,
    floats: &[f32],
) {
    let byte_len: usize = size_of_val(floats);
    // SAFETY: `floats` is a valid contiguous `f32` slice spanning `byte_len` bytes.
    let raw: &[u8] = unsafe { from_raw_parts(floats.as_ptr().cast::<u8>(), byte_len) };
    // SAFETY: `raw` remains valid during synchronous `bufferData`.
    let view: Uint8Array = unsafe { Uint8Array::view(raw) };
    gl.bind_buffer(WebGl2RenderingContext::PIXEL_UNPACK_BUFFER, Some(pbo));
    gl.buffer_data_with_array_buffer_view(
        WebGl2RenderingContext::PIXEL_UNPACK_BUFFER,
        view.as_ref(),
        WebGl2RenderingContext::STREAM_DRAW,
    );
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(tex));
    let _: Result<(), JsValue> = gl
        .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_i32(
            WebGl2RenderingContext::TEXTURE_2D,
            0,
            WebGl2RenderingContext::RGBA32F as i32,
            width.max(1),
            height.max(1),
            0,
            WebGl2RenderingContext::RGBA,
            WebGl2RenderingContext::FLOAT,
            0,
        );
    gl.bind_buffer(WebGl2RenderingContext::PIXEL_UNPACK_BUFFER, None);
}

/// Lazily initializes WebGL2 `DirectGpuScenePass::PbrScene` resources and polls `KHR_parallel_shader_compile` readiness without stalling the browser thread.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&mut Option<WebGl2PbrResources>` - Lazy slot stored on `WebGl2ScenePipeline`.
///
/// # Returns
///
/// - `bool` - `true` when programs are fully linked and ready for rendering.
fn web_ensure_gl2_pbr_resources(
    gl: &WebGl2RenderingContext,
    slot: &mut Option<WebGl2PbrResources>,
) -> bool {
    if slot.is_none() {
        let parallel_compile: bool = gl
            .get_extension(WEB_GL2_EXT_PARALLEL_SHADER_COMPILE)
            .ok()
            .flatten()
            .is_some();
        let Some(sky_program) = web_start_gl2_program_async(
            gl,
            GLSL_ES3_PBR_SKY_VERT_SHADER,
            GLSL_ES3_PBR_SKY_FRAG_SHADER,
        ) else {
            return false;
        };
        let Some(scene_program) = web_start_gl2_program_async(
            gl,
            GLSL_ES3_PBR_SCENE_VERT_SHADER,
            GLSL_ES3_PBR_SCENE_FRAG_SHADER,
        ) else {
            return false;
        };
        let Some(vao) = gl.create_vertex_array() else {
            return false;
        };
        let Some(vert_vbo) = gl.create_buffer() else {
            return false;
        };
        let Some(idx_ebo) = gl.create_buffer() else {
            return false;
        };
        let Some(skin_vbo) = gl.create_buffer() else {
            return false;
        };
        let Some(inst_vbo) = gl.create_buffer() else {
            return false;
        };
        let Some(pbo) = gl.create_buffer() else {
            return false;
        };
        let Some(bone_tex) = web_create_gl2_data_tex(gl) else {
            return false;
        };
        let Some(mat_tex) = web_create_gl2_data_tex(gl) else {
            return false;
        };
        let Some(light_tex) = web_create_gl2_data_tex(gl) else {
            return false;
        };
        let Some(morph_tex) = web_create_gl2_data_tex(gl) else {
            return false;
        };
        let Some(dummy_white_tex) = gl.create_texture() else {
            return false;
        };
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&dummy_white_tex));
        let white_px: [u8; 4] = [255, 255, 255, 255];
        let _: Result<(), JsValue> = gl
            .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
                WebGl2RenderingContext::TEXTURE_2D,
                0,
                WebGl2RenderingContext::RGBA8 as i32,
                1,
                1,
                0,
                WebGl2RenderingContext::RGBA,
                WebGl2RenderingContext::UNSIGNED_BYTE,
                Some(&white_px),
            );
        gl.tex_parameteri(
            WebGl2RenderingContext::TEXTURE_2D,
            WebGl2RenderingContext::TEXTURE_MIN_FILTER,
            WebGl2RenderingContext::LINEAR as i32,
        );
        gl.tex_parameteri(
            WebGl2RenderingContext::TEXTURE_2D,
            WebGl2RenderingContext::TEXTURE_MAG_FILTER,
            WebGl2RenderingContext::LINEAR as i32,
        );
        gl.bind_vertex_array(Some(&vao));
        gl.bind_buffer(WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER, Some(&idx_ebo));
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&vert_vbo));
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_i_pointer_with_i32(0, 4, WebGl2RenderingContext::UNSIGNED_SHORT, 24, 0);
        gl.vertex_attrib_divisor(0, 0);
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_i_pointer_with_i32(1, 4, WebGl2RenderingContext::SHORT, 24, 8);
        gl.vertex_attrib_divisor(1, 0);
        gl.enable_vertex_attrib_array(2);
        gl.vertex_attrib_i_pointer_with_i32(2, 2, WebGl2RenderingContext::UNSIGNED_INT, 24, 16);
        gl.vertex_attrib_divisor(2, 0);
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&skin_vbo));
        gl.disable_vertex_attrib_array(3);
        gl.vertex_attrib_i4ui(3, 0, 0, 0, 0);
        gl.disable_vertex_attrib_array(4);
        gl.vertex_attrib4f(4, 1.0, 0.0, 0.0, 0.0);
        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&inst_vbo));
        for attr in 0u32..6u32 {
            let loc: u32 = 5 + attr;
            gl.enable_vertex_attrib_array(loc);
            gl.vertex_attrib_pointer_with_i32(
                loc,
                4,
                WebGl2RenderingContext::FLOAT,
                false,
                112,
                (attr * 16) as i32,
            );
            gl.vertex_attrib_divisor(loc, 1);
        }
        gl.enable_vertex_attrib_array(11);
        gl.vertex_attrib_i_pointer_with_i32(11, 4, WebGl2RenderingContext::UNSIGNED_INT, 112, 96);
        gl.vertex_attrib_divisor(11, 1);
        gl.bind_vertex_array(None);
        *slot = Some(WebGl2PbrResources {
            sky_program,
            scene_program,
            programs_ready: false,
            programs_failed: false,
            parallel_compile,
            sky_vp_loc: None,
            sky_cam_loc: None,
            sky_sun_fog_loc: None,
            sky_sun_col_loc: None,
            sky_hor_loc: None,
            sky_zen_agx_loc: None,
            vp_loc: None,
            cam_exp_loc: None,
            sun_fog_loc: None,
            sun_col_loc: None,
            hor_loc: None,
            zen_agx_loc: None,
            ibl_sh_loc: None,
            batch_params_loc: None,
            draw_offsets_loc: None,
            morph_weights_loc: None,
            vao,
            vert_vbo,
            vert_cap: 0,
            vert_base_off: 0,
            idx_ebo,
            idx_cap: 0,
            skin_vbo,
            skin_cap: 0,
            skin_base_off: 0,
            has_skin_verts: false,
            mesh_rev: 0,
            inst_vbo,
            inst_cap: 0,
            inst_base_off: 0,
            pbo,
            bone_tex,
            mat_tex,
            light_tex,
            morph_tex,
            dummy_white_tex,
            textures: HashMap::new(),
            data_tex_scratch: Vec::new(),
        });
    }
    let Some(res) = slot.as_mut() else {
        return false;
    };
    if res.programs_ready {
        return true;
    }
    if res.programs_failed {
        return false;
    }
    if res.parallel_compile {
        let sky_done: bool = gl
            .get_program_parameter(&res.sky_program, WEB_GL2_COMPLETION_STATUS_KHR)
            .as_bool()
            .unwrap_or(true);
        let scene_done: bool = gl
            .get_program_parameter(&res.scene_program, WEB_GL2_COMPLETION_STATUS_KHR)
            .as_bool()
            .unwrap_or(true);
        if !sky_done || !scene_done {
            return false;
        }
    }
    let sky_ok: bool = gl
        .get_program_parameter(&res.sky_program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false);
    let scene_ok: bool = gl
        .get_program_parameter(&res.scene_program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false);
    if !sky_ok || !scene_ok {
        res.programs_failed = true;
        let sky_log: String = gl
            .get_program_info_log(&res.sky_program)
            .unwrap_or_default();
        let scene_log: String = gl
            .get_program_info_log(&res.scene_program)
            .unwrap_or_default();
        console::error_1(&JsValue::from_str(&format!(
            "euv WebGL2 PBR program link failed: sky={sky_ok} ({sky_log}); scene={scene_ok} ({scene_log})"
        )));
        return false;
    }
    res.sky_vp_loc = gl.get_uniform_location(&res.sky_program, WEB_GL2_SCENE_UNIFORM_VIEW_PROJ);
    res.sky_cam_loc = gl.get_uniform_location(&res.sky_program, WEB_GL2_PBR_UNIFORM_CAM_EXP);
    res.sky_sun_fog_loc = gl.get_uniform_location(&res.sky_program, WEB_GL2_SCENE_UNIFORM_SUN_FOG);
    res.sky_sun_col_loc = gl.get_uniform_location(&res.sky_program, WEB_GL2_SCENE_UNIFORM_SUN_COL);
    res.sky_hor_loc = gl.get_uniform_location(&res.sky_program, WEB_GL2_SCENE_UNIFORM_SKY_HOR);
    res.sky_zen_agx_loc =
        gl.get_uniform_location(&res.sky_program, WEB_GL2_PBR_UNIFORM_SKY_ZEN_AGX);
    res.vp_loc = gl.get_uniform_location(&res.scene_program, WEB_GL2_SCENE_UNIFORM_VIEW_PROJ);
    res.cam_exp_loc = gl.get_uniform_location(&res.scene_program, WEB_GL2_PBR_UNIFORM_CAM_EXP);
    res.sun_fog_loc = gl.get_uniform_location(&res.scene_program, WEB_GL2_SCENE_UNIFORM_SUN_FOG);
    res.sun_col_loc = gl.get_uniform_location(&res.scene_program, WEB_GL2_SCENE_UNIFORM_SUN_COL);
    res.hor_loc = gl.get_uniform_location(&res.scene_program, WEB_GL2_SCENE_UNIFORM_SKY_HOR);
    res.zen_agx_loc = gl.get_uniform_location(&res.scene_program, WEB_GL2_PBR_UNIFORM_SKY_ZEN_AGX);
    res.ibl_sh_loc = gl.get_uniform_location(&res.scene_program, WEB_GL2_PBR_UNIFORM_IBL_SH);
    res.batch_params_loc =
        gl.get_uniform_location(&res.scene_program, WEB_GL2_PBR_UNIFORM_BATCH_PARAMS);
    res.draw_offsets_loc =
        gl.get_uniform_location(&res.scene_program, WEB_GL2_PBR_UNIFORM_DRAW_OFFSETS);
    res.morph_weights_loc =
        gl.get_uniform_location(&res.scene_program, WEB_GL2_PBR_UNIFORM_MORPH_WEIGHTS);
    gl.use_program(Some(&res.scene_program));
    let sampler_bindings: [(&str, i32); 9] = [
        (WEB_GL2_PBR_UNIFORM_TEX_BASE, 0),
        (WEB_GL2_PBR_UNIFORM_TEX_MR, 1),
        (WEB_GL2_PBR_UNIFORM_TEX_NORMAL, 2),
        (WEB_GL2_PBR_UNIFORM_TEX_OCC, 3),
        (WEB_GL2_PBR_UNIFORM_TEX_EMISSIVE, 4),
        (WEB_GL2_PBR_UNIFORM_BONE_TEX, 5),
        (WEB_GL2_PBR_UNIFORM_MAT_TEX, 6),
        (WEB_GL2_PBR_UNIFORM_LIGHT_TEX, 7),
        (WEB_GL2_PBR_UNIFORM_MORPH_TEX, 8),
    ];
    for &(name, unit) in sampler_bindings.iter() {
        if let Some(loc) = gl.get_uniform_location(&res.scene_program, name) {
            gl.uniform1i(Some(&loc), unit);
        }
    }
    res.programs_ready = true;
    true
}

/// Applies incremental `GpuTextureMipUpload` records to the WebGL2 resident mipmapped texture pool via `texSubImage2D` and `TEXTURE_BASE_LEVEL` progressive clamping.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&mut WebGl2PbrResources` - Resident PBR texture pool.
/// - `&[GpuTextureMipUpload]` - Budget-capped incremental mipmap uploads for this frame.
fn web_apply_gl2_pbr_mip_uploads(
    gl: &WebGl2RenderingContext,
    res: &mut WebGl2PbrResources,
    uploads: &[GpuTextureMipUpload],
) {
    if uploads.is_empty() {
        return;
    }
    gl.bind_buffer(WebGl2RenderingContext::PIXEL_UNPACK_BUFFER, None);
    gl.pixel_storei(WebGl2RenderingContext::UNPACK_ALIGNMENT, 1);
    for up in uploads.iter() {
        let mip: u8 = up.get_mip_level();
        let shift: u32 = u32::from(mip.min(13));
        let base_w: u32 = up
            .get_width()
            .max(1)
            .checked_shl(shift)
            .unwrap_or(4096)
            .clamp(1, 4096);
        let base_h: u32 = up
            .get_height()
            .max(1)
            .checked_shl(shift)
            .unwrap_or(4096)
            .clamp(1, 4096);
        let slot: u32 = up.get_texture_slot();
        let needs_alloc: bool = match res.textures.get(&slot) {
            Some(existing) => existing.base_width != base_w || existing.base_height != base_h,
            None => true,
        };
        if needs_alloc {
            if let Some(old) = res.textures.remove(&slot) {
                gl.delete_texture(Some(&old.tex));
            }
            let Some(tex) = gl.create_texture() else {
                continue;
            };
            let max_dim: u32 = base_w.max(base_h);
            let total_mips: u8 = (32u32.saturating_sub(max_dim.leading_zeros())).clamp(1, 13) as u8;
            gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&tex));
            gl.tex_storage_2d(
                WebGl2RenderingContext::TEXTURE_2D,
                i32::from(total_mips),
                WebGl2RenderingContext::RGBA8,
                base_w as i32,
                base_h as i32,
            );
            gl.tex_parameteri(
                WebGl2RenderingContext::TEXTURE_2D,
                WebGl2RenderingContext::TEXTURE_MIN_FILTER,
                WebGl2RenderingContext::LINEAR_MIPMAP_LINEAR as i32,
            );
            gl.tex_parameteri(
                WebGl2RenderingContext::TEXTURE_2D,
                WebGl2RenderingContext::TEXTURE_MAG_FILTER,
                WebGl2RenderingContext::LINEAR as i32,
            );
            gl.tex_parameteri(
                WebGl2RenderingContext::TEXTURE_2D,
                WebGl2RenderingContext::TEXTURE_WRAP_S,
                WebGl2RenderingContext::REPEAT as i32,
            );
            gl.tex_parameteri(
                WebGl2RenderingContext::TEXTURE_2D,
                WebGl2RenderingContext::TEXTURE_WRAP_T,
                WebGl2RenderingContext::REPEAT as i32,
            );
            gl.tex_parameteri(
                WebGl2RenderingContext::TEXTURE_2D,
                WebGl2RenderingContext::TEXTURE_MAX_LEVEL,
                i32::from(total_mips.saturating_sub(1)),
            );
            let _: Option<WebGl2ResidentMipTexture> = res.textures.insert(
                slot,
                WebGl2ResidentMipTexture {
                    tex,
                    base_width: base_w,
                    base_height: base_h,
                    total_mips,
                    min_lod_clamp: total_mips.saturating_sub(1),
                },
            );
        }
        let Some(entry) = res.textures.get_mut(&slot) else {
            continue;
        };
        if mip >= entry.total_mips {
            continue;
        }
        let mip_w: u32 = (entry.base_width >> shift).max(1);
        let mip_h: u32 = (entry.base_height >> shift).max(1);
        let need_bytes: usize = (mip_w as usize)
            .saturating_mul(mip_h as usize)
            .saturating_mul(4);
        let rgba8: &[u8] = up.get_rgba8().as_slice();
        if rgba8.len() < need_bytes {
            continue;
        }
        // SAFETY: `rgba8` remains valid across synchronous `texSubImage2D`.
        let view: Uint8Array = unsafe { Uint8Array::view(&rgba8[..need_bytes]) };
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&entry.tex));
        let _: Result<(), JsValue> =
            gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_array_buffer_view_and_src_offset(
                WebGl2RenderingContext::TEXTURE_2D,
                i32::from(mip),
                0,
                0,
                mip_w as i32,
                mip_h as i32,
                WebGl2RenderingContext::RGBA,
                WebGl2RenderingContext::UNSIGNED_BYTE,
                view.as_ref(),
                0,
            );
        let next_clamp: u8 = up
            .get_min_lod_clamp()
            .min(mip)
            .min(entry.total_mips.saturating_sub(1));
        entry.min_lod_clamp = next_clamp;
        gl.tex_parameteri(
            WebGl2RenderingContext::TEXTURE_2D,
            WebGl2RenderingContext::TEXTURE_BASE_LEVEL,
            i32::from(next_clamp),
        );
    }
}

/// Computes the union normalized UV bounds `[u0, v0_top, u1, v1_bot]` of all `PrimKind::ExternalGpuSurface` primitives intersecting one tile surface slice, or `None` when the tile does not touch the scene viewport.
///
/// # Arguments
///
/// - `&GpuFrameSubmission` - Direct-GPU frame payload.
/// - `(f32, f32)` - Physical pixel origin `(tile_origin_x, tile_origin_y)` of this surface slice.
/// - `(i32, i32)` - Active drawing buffer `(draw_w, draw_h)` in physical pixels.
///
/// # Returns
///
/// - `Option<[f32; 4]>` - Normalized top-down UV sub-rect `[u0, v0_top, u1, v1_bot]` in `[0.0, 1.0]`, or `None` when this tile skips the scene pass.
#[must_use]
fn web_scene_pass_tile_uv_bounds(
    submission: &GpuFrameSubmission,
    tile_origin: (f32, f32),
    draw_dims: (i32, i32),
) -> Option<[f32; 4]> {
    let tile_x0: f32 = tile_origin.0;
    let tile_y0: f32 = tile_origin.1;
    let tile_x1: f32 = tile_x0 + (draw_dims.0.max(1) as f32);
    let tile_y1: f32 = tile_y0 + (draw_dims.1.max(1) as f32);
    let mut found: bool = false;
    let mut min_u: f32 = 1.0;
    let mut min_v: f32 = 1.0;
    let mut max_u: f32 = 0.0;
    let mut max_v: f32 = 0.0;
    for batch in submission.get_batches().iter() {
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() != PrimKind::ExternalGpuSurface {
                continue;
            }
            let rect: [f32; 4] = prim.get_rect();
            let clip: [f32; 4] = prim.get_clip_rect();
            let qw: f32 = rect[2];
            let qh: f32 = rect[3];
            if qw <= 0.0 || qh <= 0.0 {
                continue;
            }
            let qx0: f32 = rect[0];
            let qy0: f32 = rect[1];
            let qx1: f32 = qx0 + qw;
            let qy1: f32 = qy0 + qh;
            let vx0: f32 = qx0.max(clip[0]).max(tile_x0);
            let vy0: f32 = qy0.max(clip[1]).max(tile_y0);
            let vx1: f32 = qx1.min(clip[2]).min(tile_x1);
            let vy1: f32 = qy1.min(clip[3]).min(tile_y1);
            if vx1 <= vx0 || vy1 <= vy0 {
                continue;
            }
            let u0: f32 = ((vx0 - qx0) / qw).clamp(0.0, 1.0);
            let v0: f32 = ((vy0 - qy0) / qh).clamp(0.0, 1.0);
            let u1: f32 = ((vx1 - qx0) / qw).clamp(0.0, 1.0);
            let v1: f32 = ((vy1 - qy0) / qh).clamp(0.0, 1.0);
            if u1 <= u0 || v1 <= v0 {
                continue;
            }
            min_u = min_u.min(u0);
            min_v = min_v.min(v0);
            max_u = max_u.max(u1);
            max_v = max_v.max(v1);
            found = true;
        }
    }
    if found {
        Some([min_u, min_v, max_u, max_v])
    } else {
        None
    }
}

/// Returns whether any visible `PrimKind::BackdropBlur` primitive in `submission` intersects one tile surface slice.
///
/// # Arguments
///
/// - `&GpuFrameSubmission` - Direct-GPU frame payload.
/// - `(f32, f32)` - Physical pixel origin `(tile_origin_x, tile_origin_y)` of this surface slice.
/// - `(i32, i32)` - Active drawing buffer `(draw_w, draw_h)` in physical pixels.
///
/// # Returns
///
/// - `bool` - `true` when at least one `BackdropBlur` primitive intersects this tile.
#[must_use]
fn web_tile_has_backdrop_blur(
    submission: &GpuFrameSubmission,
    tile_origin: (f32, f32),
    draw_dims: (i32, i32),
) -> bool {
    let tile_x0: f32 = tile_origin.0;
    let tile_y0: f32 = tile_origin.1;
    let tile_x1: f32 = tile_x0 + (draw_dims.0.max(1) as f32);
    let tile_y1: f32 = tile_y0 + (draw_dims.1.max(1) as f32);
    for batch in submission.get_batches().iter() {
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() != PrimKind::BackdropBlur {
                continue;
            }
            let rect: [f32; 4] = prim.get_rect();
            let clip: [f32; 4] = prim.get_clip_rect();
            let vx0: f32 = rect[0].max(clip[0]).max(tile_x0);
            let vy0: f32 = rect[1].max(clip[1]).max(tile_y0);
            let vx1: f32 = (rect[0] + rect[2]).min(clip[2]).min(tile_x1);
            let vy1: f32 = (rect[1] + rect[3]).min(clip[3]).min(tile_y1);
            if vx1 > vx0 && vy1 > vy0 {
                return true;
            }
        }
    }
    false
}

/// Synchronizes the primary canvas `data-euv-tiled` DOM attribute only when the active tile grid `(columns, rows)` transitions, avoiding per-frame DOM writes.
///
/// # Arguments
///
/// - `Option<&HtmlCanvasElement>` - Primary foreground `<canvas>` element.
/// - `&mut (u32, u32)` - Cached previously applied `(columns, rows)` grid state.
/// - `u32` - Active tile column count (`1` when single-canvas untiled).
/// - `u32` - Active tile row count (`1` when single-canvas untiled).
pub(crate) fn web_sync_canvas_tiled_attr(
    canvas: Option<&HtmlCanvasElement>,
    active_tile_grid: &mut (u32, u32),
    columns: u32,
    rows: u32,
) {
    let next_grid: (u32, u32) = (columns.max(1), rows.max(1));
    if *active_tile_grid == next_grid {
        return;
    }
    if let Some(el) = canvas {
        if next_grid.0 > 1 || next_grid.1 > 1 {
            let label: String = format!("{}x{}", next_grid.0, next_grid.1);
            drop(el.set_attribute(WEB_ATTR_DATA_TILED, &label));
        } else {
            drop(el.remove_attribute(WEB_ATTR_DATA_TILED));
        }
    }
    *active_tile_grid = next_grid;
}

/// Executes a hardware WebGL2 `OceanFluid` or `World3d` offscreen scene pass into `scene.scene_color_tex` with optional partial-tile scissoring and zero CPU pixel rasterization.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL2 context.
/// - `&mut WebGl2ScenePipeline` - Compiled hardware scene pipeline bundle.
/// - `u32` - Active `GL_MAX_TEXTURE_SIZE`.
/// - `&DirectGpuScenePass` - Hardware ocean or 3D scene pass payload.
/// - `[f32; 4]` - Normalized top-down UV bounds `[u0, v0_top, u1, v1_bot]` needed by the active tile.
fn web_execute_gl2_scene_pass(
    gl: &WebGl2RenderingContext,
    scene: &mut WebGl2ScenePipeline,
    max_tex_dim: u32,
    pass: &DirectGpuScenePass,
    uv_bounds: [f32; 4],
) {
    let max_dim: u32 = max_tex_dim.clamp(256, WEB_GL2_MAX_SINGLE_SURFACE_DIM);
    let (req_w, req_h): (u32, u32) = match pass {
        DirectGpuScenePass::OceanFluid(ocean) => (
            ocean.get_target_width().clamp(64, max_dim),
            ocean.get_target_height().clamp(64, max_dim),
        ),
        DirectGpuScenePass::World3d(world) => (
            world.get_target_width().clamp(64, max_dim),
            world.get_target_height().clamp(64, max_dim),
        ),
        DirectGpuScenePass::PbrScene(pbr) => (
            pbr.get_target_width().clamp(64, max_dim),
            pbr.get_target_height().clamp(64, max_dim),
        ),
    };
    if scene.scene_dims != (req_w, req_h) {
        gl.bind_texture(
            WebGl2RenderingContext::TEXTURE_2D,
            Some(&scene.scene_color_tex),
        );
        let _: Result<(), JsValue> = gl
            .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
                WebGl2RenderingContext::TEXTURE_2D,
                0,
                WebGl2RenderingContext::RGBA8 as i32,
                req_w as i32,
                req_h as i32,
                0,
                WebGl2RenderingContext::RGBA,
                WebGl2RenderingContext::UNSIGNED_BYTE,
                None,
            );
        gl.bind_renderbuffer(
            WebGl2RenderingContext::RENDERBUFFER,
            Some(&scene.scene_depth_rbo),
        );
        gl.renderbuffer_storage(
            WebGl2RenderingContext::RENDERBUFFER,
            WebGl2RenderingContext::DEPTH_COMPONENT24,
            req_w as i32,
            req_h as i32,
        );
        scene.scene_dims = (req_w, req_h);
    }
    let want_msaa: bool = matches!(
        pass,
        DirectGpuScenePass::World3d(_) | DirectGpuScenePass::PbrScene(_)
    ) && scene.scene_msaa_samples > 0
        && scene.scene_msaa_fbo.is_some();
    let mut use_msaa: bool = false;
    if want_msaa
        && let (Some(mfbo), Some(mcol), Some(mdep)) = (
            scene.scene_msaa_fbo.as_ref(),
            scene.scene_msaa_color_rbo.as_ref(),
            scene.scene_msaa_depth_rbo.as_ref(),
        )
    {
        if scene.scene_msaa_dims != (req_w, req_h) {
            gl.bind_renderbuffer(WebGl2RenderingContext::RENDERBUFFER, Some(mcol));
            gl.renderbuffer_storage_multisample(
                WebGl2RenderingContext::RENDERBUFFER,
                scene.scene_msaa_samples,
                WebGl2RenderingContext::RGBA8,
                req_w as i32,
                req_h as i32,
            );
            gl.bind_renderbuffer(WebGl2RenderingContext::RENDERBUFFER, Some(mdep));
            gl.renderbuffer_storage_multisample(
                WebGl2RenderingContext::RENDERBUFFER,
                scene.scene_msaa_samples,
                WebGl2RenderingContext::DEPTH_COMPONENT24,
                req_w as i32,
                req_h as i32,
            );
            gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(mfbo));
            if gl.check_framebuffer_status(WebGl2RenderingContext::FRAMEBUFFER)
                == WebGl2RenderingContext::FRAMEBUFFER_COMPLETE
            {
                scene.scene_msaa_dims = (req_w, req_h);
                use_msaa = true;
            } else {
                scene.scene_msaa_samples = 0;
                scene.scene_msaa_dims = (0, 0);
            }
        } else {
            gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(mfbo));
            use_msaa = true;
        }
    }
    if !use_msaa {
        gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(&scene.scene_fbo));
    }
    let [u0, v0_top, u1, v1_bot]: [f32; 4] = uv_bounds;
    let has_full_uv: bool = u0 <= 0.0005 && v0_top <= 0.0005 && u1 >= 0.9995 && v1_bot >= 0.9995;
    let use_scissor: bool = !has_full_uv;
    let (mut blit_x0, mut blit_y0, mut blit_x1, mut blit_y1): (i32, i32, i32, i32) =
        (0, 0, req_w as i32, req_h as i32);
    if use_scissor {
        let fbo_w_f: f32 = req_w as f32;
        let fbo_h_f: f32 = req_h as f32;
        let fbo_w_i: i32 = req_w as i32;
        let fbo_h_i: i32 = req_h as i32;
        let sc_x0: i32 =
            ((u0 * fbo_w_f).floor() as i32 - WEB_GL2_SCENE_SCISSOR_PAD_PX).clamp(0, fbo_w_i);
        let sc_x1: i32 =
            ((u1 * fbo_w_f).ceil() as i32 + WEB_GL2_SCENE_SCISSOR_PAD_PX).clamp(0, fbo_w_i);
        let sc_y0: i32 = (((1.0 - v1_bot) * fbo_h_f).floor() as i32 - WEB_GL2_SCENE_SCISSOR_PAD_PX)
            .clamp(0, fbo_h_i);
        let sc_y1: i32 = (((1.0 - v0_top) * fbo_h_f).ceil() as i32 + WEB_GL2_SCENE_SCISSOR_PAD_PX)
            .clamp(0, fbo_h_i);
        let sc_w: i32 = sc_x1 - sc_x0;
        let sc_h: i32 = sc_y1 - sc_y0;
        if sc_w <= 0 || sc_h <= 0 {
            gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
            return;
        }
        blit_x0 = sc_x0;
        blit_y0 = sc_y0;
        blit_x1 = sc_x1;
        blit_y1 = sc_y1;
        gl.enable(WebGl2RenderingContext::SCISSOR_TEST);
        gl.scissor(sc_x0, sc_y0, sc_w, sc_h);
    } else {
        gl.disable(WebGl2RenderingContext::SCISSOR_TEST);
    }
    gl.viewport(0, 0, req_w as i32, req_h as i32);
    match pass {
        DirectGpuScenePass::OceanFluid(ocean) => {
            if web_ensure_gl2_ocean_resources(gl, scene) {
                let wake_width: u32 = ocean.get_wake_width().max(1);
                let wake_height: u32 = ocean.get_wake_height().max(1);
                let wake_bytes: &[u8] = ocean.get_wake_rgba8().as_slice();
                let req_wake: usize = (wake_width as usize)
                    .saturating_mul(wake_height as usize)
                    .saturating_mul(4);
                if wake_bytes.len() >= req_wake
                    && (scene.wake_dims != (wake_width, wake_height) || ocean.get_has_active_wake())
                {
                    gl.active_texture(WebGl2RenderingContext::TEXTURE0);
                    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&scene.wake_tex));
                    web_configure_gl2_unpack_state(gl);
                    gl.pixel_storei(WebGl2RenderingContext::UNPACK_ROW_LENGTH, 0);
                    gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_PIXELS, 0);
                    gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_ROWS, 0);
                    // SAFETY: `wake_bytes` remains valid in WASM linear memory for synchronous upload.
                    let view: Uint8Array = unsafe { Uint8Array::view(wake_bytes) };
                    if scene.wake_dims != (wake_width, wake_height) {
                        let _: Result<(), JsValue> = gl
                            .tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
                                WebGl2RenderingContext::TEXTURE_2D,
                                0,
                                WebGl2RenderingContext::RGBA8 as i32,
                                wake_width as i32,
                                wake_height as i32,
                                0,
                                WebGl2RenderingContext::RGBA,
                                WebGl2RenderingContext::UNSIGNED_BYTE,
                                Some(view.as_ref()),
                            );
                        scene.wake_dims = (wake_width, wake_height);
                    } else {
                        let _: Result<(), JsValue> = gl
                            .tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_array_buffer_view(
                                WebGl2RenderingContext::TEXTURE_2D,
                                0,
                                0,
                                0,
                                wake_width as i32,
                                wake_height as i32,
                                WebGl2RenderingContext::RGBA,
                                WebGl2RenderingContext::UNSIGNED_BYTE,
                                Some(view.as_ref()),
                            );
                    }
                }
                if let Some(ocean_res) = scene.ocean.as_mut() {
                    gl.disable(WebGl2RenderingContext::DEPTH_TEST);
                    gl.disable(WebGl2RenderingContext::BLEND);
                    gl.use_program(Some(&ocean_res.ocean_program));
                    gl.active_texture(WebGl2RenderingContext::TEXTURE0);
                    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&scene.wake_tex));
                    let boat_uv: [f32; 2] = ocean.get_boat_uv();
                    let sun: [f32; 3] = ocean.get_sun_dir();
                    if let Some(loc) = ocean_res.ocean_time_loc.as_ref() {
                        gl.uniform4f(
                            Some(loc),
                            ocean.get_sim_time(),
                            ocean.get_agitation(),
                            ocean.get_horizon_v(),
                            ocean.get_aspect(),
                        );
                    }
                    if let Some(loc) = ocean_res.ocean_roll_loc.as_ref() {
                        gl.uniform4f(
                            Some(loc),
                            ocean.get_roll_cos(),
                            ocean.get_roll_sin(),
                            boat_uv[0],
                            boat_uv[1],
                        );
                    }
                    if let Some(loc) = ocean_res.ocean_sun_loc.as_ref() {
                        gl.uniform4f(
                            Some(loc),
                            sun[0],
                            sun[1],
                            sun[2],
                            if ocean.get_has_active_wake() {
                                1.0
                            } else {
                                0.0
                            },
                        );
                    }
                    gl.bind_vertex_array(None);
                    gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 3);
                    let boat_verts: &[GpuOceanBoatVertex] = ocean.get_boat_vertices().as_slice();
                    if !boat_verts.is_empty() {
                        let byte_len: usize = size_of_val(boat_verts);
                        // SAFETY: `GpuOceanBoatVertex` is `#[repr(C)]` 32 bytes with no padding.
                        let raw: &[u8] =
                            unsafe { from_raw_parts(boat_verts.as_ptr().cast::<u8>(), byte_len) };
                        // SAFETY: `raw` remains valid during synchronous `bufferSubData`.
                        let view: Uint8Array = unsafe { Uint8Array::view(raw) };
                        gl.disable(WebGl2RenderingContext::BLEND);
                        gl.depth_mask(true);
                        gl.clear_depth(1.0);
                        gl.clear(WebGl2RenderingContext::DEPTH_BUFFER_BIT);
                        gl.enable(WebGl2RenderingContext::DEPTH_TEST);
                        gl.depth_func(WebGl2RenderingContext::LESS);
                        gl.use_program(Some(&ocean_res.boat_program));
                        gl.bind_vertex_array(Some(&ocean_res.boat_vao));
                        gl.bind_buffer(
                            WebGl2RenderingContext::ARRAY_BUFFER,
                            Some(&ocean_res.boat_vbo),
                        );
                        if byte_len > ocean_res.boat_vbo_cap {
                            ocean_res.boat_vbo_cap = byte_len.max(1024).next_power_of_two();
                            gl.buffer_data_with_i32(
                                WebGl2RenderingContext::ARRAY_BUFFER,
                                ocean_res.boat_vbo_cap as i32,
                                WebGl2RenderingContext::STREAM_DRAW,
                            );
                        }
                        gl.buffer_sub_data_with_i32_and_array_buffer_view(
                            WebGl2RenderingContext::ARRAY_BUFFER,
                            0,
                            view.as_ref(),
                        );
                        gl.draw_arrays(
                            WebGl2RenderingContext::TRIANGLES,
                            0,
                            boat_verts.len() as i32,
                        );
                        gl.bind_vertex_array(None);
                        gl.disable(WebGl2RenderingContext::DEPTH_TEST);
                        gl.depth_mask(false);
                    }
                }
            }
        }
        DirectGpuScenePass::World3d(world) => {
            if web_ensure_gl2_world3d_resources(gl, scene)
                && let Some(world_res) = scene.world3d.as_mut()
            {
                let cam: [f32; 4] = world.get_camera_pos();
                let sun_fog: [f32; 4] = world.get_sun_dir_fog();
                let sun_col: [f32; 4] = world.get_sun_color_ambient();
                let sky_hor: [f32; 4] = world.get_sky_horizon_tod();
                let sky_zen: [f32; 4] = world.get_sky_zenith_aspect();
                gl.disable(WebGl2RenderingContext::BLEND);
                gl.depth_mask(true);
                gl.clear_depth(1.0);
                gl.clear_color(0.04, 0.05, 0.09, 1.0);
                gl.clear(
                    WebGl2RenderingContext::COLOR_BUFFER_BIT
                        | WebGl2RenderingContext::DEPTH_BUFFER_BIT,
                );
                let verts: &[GpuWorld3dVertex] = world.get_mesh_buffer().get_vertices().as_slice();
                let insts: &[GpuWorld3dInstance] = world.get_instances().as_slice();
                let has_meshes: bool = !verts.is_empty() && !insts.is_empty();
                if has_meshes {
                    let mesh_rev: u64 = world.get_mesh_buffer().get_revision();
                    gl.bind_vertex_array(Some(&world_res.mesh3d_vao));
                    if world_res.mesh3d_vert_rev != mesh_rev || world_res.mesh3d_vert_cap == 0 {
                        let vbytes: usize = size_of_val(verts);
                        // SAFETY: `GpuWorld3dVertex` is `#[repr(C)]` 48 bytes with no padding.
                        let raw_verts: &[u8] =
                            unsafe { from_raw_parts(verts.as_ptr().cast::<u8>(), vbytes) };
                        // SAFETY: `raw_verts` stays valid during synchronous `bufferData`.
                        let vview: Uint8Array = unsafe { Uint8Array::view(raw_verts) };
                        gl.bind_buffer(
                            WebGl2RenderingContext::ARRAY_BUFFER,
                            Some(&world_res.mesh3d_vert_vbo),
                        );
                        if vbytes > world_res.mesh3d_vert_cap {
                            let cap: usize = vbytes.max(4096).next_power_of_two();
                            gl.buffer_data_with_i32(
                                WebGl2RenderingContext::ARRAY_BUFFER,
                                cap as i32,
                                WebGl2RenderingContext::STATIC_DRAW,
                            );
                            world_res.mesh3d_vert_cap = cap;
                        }
                        gl.buffer_sub_data_with_i32_and_array_buffer_view(
                            WebGl2RenderingContext::ARRAY_BUFFER,
                            0,
                            vview.as_ref(),
                        );
                        world_res.mesh3d_vert_rev = mesh_rev;
                    }
                    let ibytes: usize = size_of_val(insts);
                    // SAFETY: `GpuWorld3dInstance` is `#[repr(C)]` 96 bytes with no padding.
                    let raw_insts: &[u8] =
                        unsafe { from_raw_parts(insts.as_ptr().cast::<u8>(), ibytes) };
                    // SAFETY: `raw_insts` stays valid during synchronous `bufferSubData`.
                    let iview: Uint8Array = unsafe { Uint8Array::view(raw_insts) };
                    gl.bind_buffer(
                        WebGl2RenderingContext::ARRAY_BUFFER,
                        Some(&world_res.mesh3d_inst_vbo),
                    );
                    if ibytes > world_res.mesh3d_inst_cap {
                        world_res.mesh3d_inst_cap = ibytes.max(4096).next_power_of_two();
                    }
                    gl.buffer_data_with_i32(
                        WebGl2RenderingContext::ARRAY_BUFFER,
                        world_res.mesh3d_inst_cap as i32,
                        WebGl2RenderingContext::STREAM_DRAW,
                    );
                    gl.buffer_sub_data_with_i32_and_array_buffer_view(
                        WebGl2RenderingContext::ARRAY_BUFFER,
                        0,
                        iview.as_ref(),
                    );
                    gl.enable(WebGl2RenderingContext::DEPTH_TEST);
                    gl.depth_func(WebGl2RenderingContext::LESS);
                    gl.depth_mask(true);
                    gl.use_program(Some(&world_res.mesh3d_program));
                    let view_proj: [f32; 16] = world.get_view_proj();
                    gl.uniform_matrix4fv_with_f32_array(
                        world_res.mesh3d_vp_loc.as_ref(),
                        false,
                        &view_proj,
                    );
                    if let Some(loc) = world_res.mesh3d_cam_loc.as_ref() {
                        gl.uniform4f(Some(loc), cam[0], cam[1], cam[2], cam[3]);
                    }
                    if let Some(loc) = world_res.mesh3d_sun_fog_loc.as_ref() {
                        gl.uniform4f(Some(loc), sun_fog[0], sun_fog[1], sun_fog[2], sun_fog[3]);
                    }
                    if let Some(loc) = world_res.mesh3d_sun_col_loc.as_ref() {
                        gl.uniform4f(Some(loc), sun_col[0], sun_col[1], sun_col[2], sun_col[3]);
                    }
                    if let Some(loc) = world_res.mesh3d_hor_loc.as_ref() {
                        gl.uniform4f(Some(loc), sky_hor[0], sky_hor[1], sky_hor[2], sky_hor[3]);
                    }
                    if let Some(loc) = world_res.mesh3d_zen_loc.as_ref() {
                        gl.uniform4f(Some(loc), sky_zen[0], sky_zen[1], sky_zen[2], sky_zen[3]);
                    }
                    for batch in world.get_draw_batches().iter() {
                        if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                            continue;
                        }
                        let base_byte_off: i32 =
                            (batch.get_instance_start() as i32).saturating_mul(96);
                        if world_res.mesh3d_inst_base_off != base_byte_off {
                            for slot_idx in 0u32..6u32 {
                                gl.vertex_attrib_pointer_with_i32(
                                    3 + slot_idx,
                                    4,
                                    WebGl2RenderingContext::FLOAT,
                                    false,
                                    96,
                                    base_byte_off + (slot_idx as i32) * 16,
                                );
                            }
                            world_res.mesh3d_inst_base_off = base_byte_off;
                        }
                        gl.draw_arrays_instanced(
                            WebGl2RenderingContext::TRIANGLES,
                            batch.get_vertex_start() as i32,
                            batch.get_vertex_count() as i32,
                            batch.get_instance_count() as i32,
                        );
                    }
                }
                gl.enable(WebGl2RenderingContext::DEPTH_TEST);
                gl.depth_func(WebGl2RenderingContext::LEQUAL);
                gl.depth_mask(false);
                gl.use_program(Some(&world_res.sky3d_program));
                let sky_vp: [f32; 16] = world.get_view_proj();
                gl.uniform_matrix4fv_with_f32_array(
                    world_res.sky3d_vp_loc.as_ref(),
                    false,
                    &sky_vp,
                );
                if let Some(loc) = world_res.sky3d_cam_loc.as_ref() {
                    gl.uniform4f(Some(loc), cam[0], cam[1], cam[2], cam[3]);
                }
                if let Some(loc) = world_res.sky3d_sun_dir_loc.as_ref() {
                    gl.uniform4f(Some(loc), sun_fog[0], sun_fog[1], sun_fog[2], sun_fog[3]);
                }
                if let Some(loc) = world_res.sky3d_sun_loc.as_ref() {
                    gl.uniform4f(Some(loc), sun_col[0], sun_col[1], sun_col[2], sun_col[3]);
                }
                if let Some(loc) = world_res.sky3d_hor_loc.as_ref() {
                    gl.uniform4f(Some(loc), sky_hor[0], sky_hor[1], sky_hor[2], sky_hor[3]);
                }
                if let Some(loc) = world_res.sky3d_zen_loc.as_ref() {
                    gl.uniform4f(Some(loc), sky_zen[0], sky_zen[1], sky_zen[2], sky_zen[3]);
                }
                gl.bind_vertex_array(None);
                gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 3);
                if has_meshes {
                    let alpha_batches: &[GpuWorld3dMeshRange] =
                        world.get_alpha_draw_batches().as_slice();
                    if !alpha_batches.is_empty() {
                        gl.bind_vertex_array(Some(&world_res.mesh3d_vao));
                        gl.bind_buffer(
                            WebGl2RenderingContext::ARRAY_BUFFER,
                            Some(&world_res.mesh3d_inst_vbo),
                        );
                        gl.use_program(Some(&world_res.mesh3d_program));
                        gl.enable(WebGl2RenderingContext::BLEND);
                        gl.blend_func_separate(
                            WebGl2RenderingContext::SRC_ALPHA,
                            WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
                            WebGl2RenderingContext::ONE,
                            WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
                        );
                        gl.depth_func(WebGl2RenderingContext::LESS);
                        gl.depth_mask(false);
                        for batch in alpha_batches.iter() {
                            if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            let base_byte_off: i32 =
                                (batch.get_instance_start() as i32).saturating_mul(96);
                            if world_res.mesh3d_inst_base_off != base_byte_off {
                                for slot_idx in 0u32..6u32 {
                                    gl.vertex_attrib_pointer_with_i32(
                                        3 + slot_idx,
                                        4,
                                        WebGl2RenderingContext::FLOAT,
                                        false,
                                        96,
                                        base_byte_off + (slot_idx as i32) * 16,
                                    );
                                }
                                world_res.mesh3d_inst_base_off = base_byte_off;
                            }
                            gl.draw_arrays_instanced(
                                WebGl2RenderingContext::TRIANGLES,
                                batch.get_vertex_start() as i32,
                                batch.get_vertex_count() as i32,
                                batch.get_instance_count() as i32,
                            );
                        }
                        gl.disable(WebGl2RenderingContext::BLEND);
                    }
                    gl.bind_vertex_array(None);
                }
                gl.depth_mask(true);
                gl.disable(WebGl2RenderingContext::DEPTH_TEST);
            }
        }
        DirectGpuScenePass::PbrScene(pbr) => {
            gl.disable(WebGl2RenderingContext::BLEND);
            gl.depth_mask(true);
            gl.clear_depth(1.0);
            gl.clear_color(0.04, 0.05, 0.09, 1.0);
            gl.clear(
                WebGl2RenderingContext::COLOR_BUFFER_BIT | WebGl2RenderingContext::DEPTH_BUFFER_BIT,
            );
            let pbr_ready: bool = web_ensure_gl2_pbr_resources(gl, &mut scene.pbr);
            if let Some(res) = scene.pbr.as_mut() {
                web_apply_gl2_pbr_mip_uploads(gl, res, pbr.get_texture_uploads().as_slice());
                if !pbr_ready {
                    if !res.programs_failed {
                        notify_frame_needed();
                    }
                } else {
                    let cam_exp: [f32; 4] = pbr.get_camera_pos_exposure();
                    let sun_fog: [f32; 4] = pbr.get_sun_dir_fog();
                    let sun_col: [f32; 4] = pbr.get_sun_color_ambient();
                    let sky_hor: [f32; 4] = pbr.get_sky_horizon_tod();
                    let sky_zen: [f32; 4] = pbr.get_sky_zenith_agx();
                    let sky_vp: [f32; 16] = pbr.get_view_proj();
                    gl.disable(WebGl2RenderingContext::DEPTH_TEST);
                    gl.depth_mask(false);
                    gl.use_program(Some(&res.sky_program));
                    gl.uniform_matrix4fv_with_f32_array(res.sky_vp_loc.as_ref(), false, &sky_vp);
                    if let Some(loc) = res.sky_cam_loc.as_ref() {
                        gl.uniform4f(Some(loc), cam_exp[0], cam_exp[1], cam_exp[2], cam_exp[3]);
                    }
                    if let Some(loc) = res.sky_sun_fog_loc.as_ref() {
                        gl.uniform4f(Some(loc), sun_fog[0], sun_fog[1], sun_fog[2], sun_fog[3]);
                    }
                    if let Some(loc) = res.sky_sun_col_loc.as_ref() {
                        gl.uniform4f(Some(loc), sun_col[0], sun_col[1], sun_col[2], sun_col[3]);
                    }
                    if let Some(loc) = res.sky_hor_loc.as_ref() {
                        gl.uniform4f(Some(loc), sky_hor[0], sky_hor[1], sky_hor[2], sky_hor[3]);
                    }
                    if let Some(loc) = res.sky_zen_agx_loc.as_ref() {
                        gl.uniform4f(Some(loc), sky_zen[0], sky_zen[1], sky_zen[2], sky_zen[3]);
                    }
                    gl.bind_vertex_array(None);
                    gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 3);
                    let mesh_buf: &GpuPbrMeshBuffer = pbr.get_mesh_buffer();
                    let verts: &[QuantizedVertex3D] = mesh_buf.get_vertices().as_slice();
                    let indices: &[u32] = mesh_buf.get_indices().as_slice();
                    let insts: &[GpuPbrInstance3D] = pbr.get_instances().as_slice();
                    let batches: &[GpuPbrDrawBatch] = pbr.get_draw_batches().as_slice();
                    if !verts.is_empty()
                        && !indices.is_empty()
                        && !insts.is_empty()
                        && !batches.is_empty()
                    {
                        gl.bind_vertex_array(Some(&res.vao));
                        let rev: u64 = mesh_buf.get_revision();
                        if res.mesh_rev != rev || res.vert_cap == 0 || res.idx_cap == 0 {
                            let vbytes: usize = size_of_val(verts);
                            // SAFETY: `QuantizedVertex3D` is `#[repr(C)]` exact 24 bytes.
                            let raw_v: &[u8] =
                                unsafe { from_raw_parts(verts.as_ptr().cast::<u8>(), vbytes) };
                            // SAFETY: `raw_v` stays valid during synchronous `bufferSubData`.
                            let vview: Uint8Array = unsafe { Uint8Array::view(raw_v) };
                            gl.bind_buffer(
                                WebGl2RenderingContext::ARRAY_BUFFER,
                                Some(&res.vert_vbo),
                            );
                            if vbytes > res.vert_cap {
                                let cap: usize = vbytes.max(4096).next_power_of_two();
                                gl.buffer_data_with_i32(
                                    WebGl2RenderingContext::ARRAY_BUFFER,
                                    cap as i32,
                                    WebGl2RenderingContext::STATIC_DRAW,
                                );
                                res.vert_cap = cap;
                            }
                            gl.buffer_sub_data_with_i32_and_array_buffer_view(
                                WebGl2RenderingContext::ARRAY_BUFFER,
                                0,
                                vview.as_ref(),
                            );
                            let ibytes: usize = size_of_val(indices);
                            // SAFETY: `indices` is a contiguous `u32` slice.
                            let raw_i: &[u8] =
                                unsafe { from_raw_parts(indices.as_ptr().cast::<u8>(), ibytes) };
                            // SAFETY: `raw_i` stays valid during synchronous `bufferSubData`.
                            let iview: Uint8Array = unsafe { Uint8Array::view(raw_i) };
                            gl.bind_buffer(
                                WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER,
                                Some(&res.idx_ebo),
                            );
                            if ibytes > res.idx_cap {
                                let cap: usize = ibytes.max(4096).next_power_of_two();
                                gl.buffer_data_with_i32(
                                    WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER,
                                    cap as i32,
                                    WebGl2RenderingContext::STATIC_DRAW,
                                );
                                res.idx_cap = cap;
                            }
                            gl.buffer_sub_data_with_i32_and_array_buffer_view(
                                WebGl2RenderingContext::ELEMENT_ARRAY_BUFFER,
                                0,
                                iview.as_ref(),
                            );
                            let skin_verts: &[QuantizedSkinVertex3D] =
                                mesh_buf.get_skin_vertices().as_slice();
                            if !skin_verts.is_empty() {
                                let sbytes: usize = size_of_val(skin_verts);
                                // SAFETY: `QuantizedSkinVertex3D` is `#[repr(C)]` exact 16 bytes.
                                let raw_s: &[u8] = unsafe {
                                    from_raw_parts(skin_verts.as_ptr().cast::<u8>(), sbytes)
                                };
                                // SAFETY: `raw_s` stays valid during synchronous `bufferSubData`.
                                let sview: Uint8Array = unsafe { Uint8Array::view(raw_s) };
                                gl.bind_buffer(
                                    WebGl2RenderingContext::ARRAY_BUFFER,
                                    Some(&res.skin_vbo),
                                );
                                if sbytes > res.skin_cap {
                                    let cap: usize = sbytes.max(4096).next_power_of_two();
                                    gl.buffer_data_with_i32(
                                        WebGl2RenderingContext::ARRAY_BUFFER,
                                        cap as i32,
                                        WebGl2RenderingContext::STATIC_DRAW,
                                    );
                                    res.skin_cap = cap;
                                }
                                gl.buffer_sub_data_with_i32_and_array_buffer_view(
                                    WebGl2RenderingContext::ARRAY_BUFFER,
                                    0,
                                    sview.as_ref(),
                                );
                                gl.enable_vertex_attrib_array(3);
                                gl.vertex_attrib_i_pointer_with_i32(
                                    3,
                                    4,
                                    WebGl2RenderingContext::UNSIGNED_SHORT,
                                    16,
                                    0,
                                );
                                gl.enable_vertex_attrib_array(4);
                                gl.vertex_attrib_pointer_with_i32(
                                    4,
                                    4,
                                    WebGl2RenderingContext::UNSIGNED_BYTE,
                                    true,
                                    16,
                                    8,
                                );
                            } else {
                                gl.disable_vertex_attrib_array(3);
                                gl.disable_vertex_attrib_array(4);
                            }
                            res.has_skin_verts = !skin_verts.is_empty();
                            res.vert_base_off = 0;
                            res.skin_base_off = 0;
                            gl.bind_buffer(
                                WebGl2RenderingContext::ARRAY_BUFFER,
                                Some(&res.vert_vbo),
                            );
                            gl.vertex_attrib_i_pointer_with_i32(
                                0,
                                4,
                                WebGl2RenderingContext::UNSIGNED_SHORT,
                                24,
                                0,
                            );
                            gl.vertex_attrib_i_pointer_with_i32(
                                1,
                                4,
                                WebGl2RenderingContext::SHORT,
                                24,
                                8,
                            );
                            gl.vertex_attrib_i_pointer_with_i32(
                                2,
                                2,
                                WebGl2RenderingContext::UNSIGNED_INT,
                                24,
                                16,
                            );
                            let morph_deltas: &[[f32; 4]] = mesh_buf.get_morph_deltas().as_slice();
                            if !morph_deltas.is_empty() {
                                let rows: usize = pack_pbr_morph_deltas_into(
                                    morph_deltas,
                                    &mut res.data_tex_scratch,
                                );
                                web_upload_gl2_rgba32f_tex(
                                    gl,
                                    &res.pbo,
                                    &res.morph_tex,
                                    256,
                                    rows as i32,
                                    res.data_tex_scratch.as_slice(),
                                );
                            }
                            res.mesh_rev = rev;
                        }
                        let inst_bytes: usize = size_of_val(insts);
                        // SAFETY: `GpuPbrInstance3D` is `#[repr(C)]` exact 112 bytes.
                        let raw_inst: &[u8] =
                            unsafe { from_raw_parts(insts.as_ptr().cast::<u8>(), inst_bytes) };
                        // SAFETY: `raw_inst` stays valid during synchronous `bufferSubData`.
                        let inst_view: Uint8Array = unsafe { Uint8Array::view(raw_inst) };
                        gl.bind_buffer(WebGl2RenderingContext::ARRAY_BUFFER, Some(&res.inst_vbo));
                        if inst_bytes > res.inst_cap {
                            res.inst_cap = inst_bytes.max(4096).next_power_of_two();
                        }
                        gl.buffer_data_with_i32(
                            WebGl2RenderingContext::ARRAY_BUFFER,
                            res.inst_cap as i32,
                            WebGl2RenderingContext::STREAM_DRAW,
                        );
                        gl.buffer_sub_data_with_i32_and_array_buffer_view(
                            WebGl2RenderingContext::ARRAY_BUFFER,
                            0,
                            inst_view.as_ref(),
                        );
                        let default_mat: [GpuMaterialData3D; 1] = [GpuMaterialData3D::default()];
                        let mats_slice: &[GpuMaterialData3D] = if pbr.get_materials().is_empty() {
                            &default_mat
                        } else {
                            pbr.get_materials().as_slice()
                        };
                        // SAFETY: `GpuMaterialData3D` is 160 bytes (`40` x `f32` = `10` RGBA32F texels).
                        let mat_floats: &[f32] = unsafe {
                            from_raw_parts(
                                mats_slice.as_ptr().cast::<f32>(),
                                mats_slice.len().saturating_mul(40),
                            )
                        };
                        web_upload_gl2_rgba32f_tex(
                            gl,
                            &res.pbo,
                            &res.mat_tex,
                            10,
                            mats_slice.len() as i32,
                            mat_floats,
                        );
                        let bones_slice: &[[f32; 16]] = pbr.get_bone_matrices().as_slice();
                        if !bones_slice.is_empty() {
                            let bone_rows: usize =
                                pack_pbr_bone_matrices_into(bones_slice, &mut res.data_tex_scratch);
                            web_upload_gl2_rgba32f_tex(
                                gl,
                                &res.pbo,
                                &res.bone_tex,
                                256,
                                bone_rows as i32,
                                res.data_tex_scratch.as_slice(),
                            );
                        }
                        let lights_slice: &[GpuPackedLocalLight] =
                            pbr.get_local_lights().as_slice();
                        if !lights_slice.is_empty() {
                            let lcount: usize = lights_slice.len().min(PBR_MAX_LOCAL_LIGHTS);
                            // SAFETY: `GpuPackedLocalLight` is 64 bytes (`16` x `f32` = `4` RGBA32F texels).
                            let light_floats: &[f32] = unsafe {
                                from_raw_parts(
                                    lights_slice.as_ptr().cast::<f32>(),
                                    lcount.saturating_mul(16),
                                )
                            };
                            web_upload_gl2_rgba32f_tex(
                                gl,
                                &res.pbo,
                                &res.light_tex,
                                4,
                                lcount as i32,
                                light_floats,
                            );
                        }
                        gl.active_texture(WebGl2RenderingContext::TEXTURE5);
                        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&res.bone_tex));
                        gl.active_texture(WebGl2RenderingContext::TEXTURE6);
                        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&res.mat_tex));
                        gl.active_texture(WebGl2RenderingContext::TEXTURE7);
                        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&res.light_tex));
                        gl.active_texture(WebGl2RenderingContext::TEXTURE8);
                        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(&res.morph_tex));
                        gl.enable(WebGl2RenderingContext::DEPTH_TEST);
                        gl.depth_func(WebGl2RenderingContext::LESS);
                        gl.depth_mask(true);
                        gl.use_program(Some(&res.scene_program));
                        let vp: [f32; 16] = pbr.get_view_proj();
                        gl.uniform_matrix4fv_with_f32_array(res.vp_loc.as_ref(), false, &vp);
                        if let Some(loc) = res.cam_exp_loc.as_ref() {
                            gl.uniform4f(Some(loc), cam_exp[0], cam_exp[1], cam_exp[2], cam_exp[3]);
                        }
                        if let Some(loc) = res.sun_fog_loc.as_ref() {
                            gl.uniform4f(Some(loc), sun_fog[0], sun_fog[1], sun_fog[2], sun_fog[3]);
                        }
                        if let Some(loc) = res.sun_col_loc.as_ref() {
                            gl.uniform4f(Some(loc), sun_col[0], sun_col[1], sun_col[2], sun_col[3]);
                        }
                        if let Some(loc) = res.hor_loc.as_ref() {
                            gl.uniform4f(Some(loc), sky_hor[0], sky_hor[1], sky_hor[2], sky_hor[3]);
                        }
                        if let Some(loc) = res.zen_agx_loc.as_ref() {
                            gl.uniform4f(Some(loc), sky_zen[0], sky_zen[1], sky_zen[2], sky_zen[3]);
                        }
                        if let Some(loc) = res.ibl_sh_loc.as_ref() {
                            let sh_arr: [[f32; 4]; 9] = pbr.get_ibl_sh();
                            let mut flat_sh: [f32; 36] = [0.0; 36];
                            for (si, coeff) in sh_arr.iter().enumerate() {
                                flat_sh[si * 4..si * 4 + 4].copy_from_slice(coeff);
                            }
                            gl.uniform4fv_with_f32_array(Some(loc), &flat_sh);
                        }
                        if let Some(loc) = res.morph_weights_loc.as_ref() {
                            let mut flat_mw: [f32; 16] = [0.0; 16];
                            let mw_src: &[f32] = pbr.get_morph_weights().as_slice();
                            let copy_len: usize = mw_src.len().min(16);
                            flat_mw[..copy_len].copy_from_slice(&mw_src[..copy_len]);
                            gl.uniform4fv_with_f32_array(Some(loc), &flat_mw);
                        }
                        let morph_stride: i32 = if !mesh_buf.get_morph_deltas().is_empty() {
                            verts.len() as i32
                        } else {
                            0
                        };
                        let light_count: i32 = lights_slice.len().min(PBR_MAX_LOCAL_LIGHTS) as i32;
                        let mut alpha_active: bool = false;
                        for batch in batches.iter() {
                            if batch.get_index_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            let want_alpha: bool =
                                batch.get_pso_variant() == PBR_PSO_VARIANT_ALPHA_BLEND;
                            if want_alpha != alpha_active {
                                if want_alpha {
                                    gl.enable(WebGl2RenderingContext::BLEND);
                                    gl.blend_func_separate(
                                        WebGl2RenderingContext::SRC_ALPHA,
                                        WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
                                        WebGl2RenderingContext::ONE,
                                        WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
                                    );
                                    gl.depth_mask(false);
                                } else {
                                    gl.disable(WebGl2RenderingContext::BLEND);
                                    gl.depth_mask(true);
                                }
                                alpha_active = want_alpha;
                            }
                            let vert_byte_off: i32 =
                                (batch.get_base_vertex() as i32).saturating_mul(24);
                            if res.vert_base_off != vert_byte_off {
                                gl.bind_buffer(
                                    WebGl2RenderingContext::ARRAY_BUFFER,
                                    Some(&res.vert_vbo),
                                );
                                gl.vertex_attrib_i_pointer_with_i32(
                                    0,
                                    4,
                                    WebGl2RenderingContext::UNSIGNED_SHORT,
                                    24,
                                    vert_byte_off,
                                );
                                gl.vertex_attrib_i_pointer_with_i32(
                                    1,
                                    4,
                                    WebGl2RenderingContext::SHORT,
                                    24,
                                    vert_byte_off.saturating_add(8),
                                );
                                gl.vertex_attrib_i_pointer_with_i32(
                                    2,
                                    2,
                                    WebGl2RenderingContext::UNSIGNED_INT,
                                    24,
                                    vert_byte_off.saturating_add(16),
                                );
                                res.vert_base_off = vert_byte_off;
                            }
                            if res.has_skin_verts {
                                let skin_byte_off: i32 =
                                    (batch.get_base_vertex() as i32).saturating_mul(16);
                                if res.skin_base_off != skin_byte_off {
                                    gl.bind_buffer(
                                        WebGl2RenderingContext::ARRAY_BUFFER,
                                        Some(&res.skin_vbo),
                                    );
                                    gl.vertex_attrib_i_pointer_with_i32(
                                        3,
                                        4,
                                        WebGl2RenderingContext::UNSIGNED_SHORT,
                                        16,
                                        skin_byte_off,
                                    );
                                    gl.vertex_attrib_pointer_with_i32(
                                        4,
                                        4,
                                        WebGl2RenderingContext::UNSIGNED_BYTE,
                                        true,
                                        16,
                                        skin_byte_off.saturating_add(8),
                                    );
                                    res.skin_base_off = skin_byte_off;
                                }
                            }
                            let base_byte_off: i32 =
                                (batch.get_instance_start() as i32).saturating_mul(112);
                            if res.inst_base_off != base_byte_off {
                                gl.bind_buffer(
                                    WebGl2RenderingContext::ARRAY_BUFFER,
                                    Some(&res.inst_vbo),
                                );
                                for attr in 0u32..6u32 {
                                    gl.vertex_attrib_pointer_with_i32(
                                        5 + attr,
                                        4,
                                        WebGl2RenderingContext::FLOAT,
                                        false,
                                        112,
                                        base_byte_off + (attr as i32) * 16,
                                    );
                                }
                                gl.vertex_attrib_i_pointer_with_i32(
                                    11,
                                    4,
                                    WebGl2RenderingContext::UNSIGNED_INT,
                                    112,
                                    base_byte_off + 96,
                                );
                                res.inst_base_off = base_byte_off;
                            }
                            let mat_idx: u32 = batch
                                .get_material_index()
                                .min(mats_slice.len().saturating_sub(1) as u32);
                            let mat_ref: &GpuMaterialData3D = &mats_slice[mat_idx as usize];
                            let tex_slots: [u32; 5] = [
                                mat_ref.get_tex_indices_a()[0],
                                mat_ref.get_tex_indices_a()[1],
                                mat_ref.get_tex_indices_a()[2],
                                mat_ref.get_tex_indices_a()[3],
                                mat_ref.get_tex_indices_b()[0],
                            ];
                            let mut tex_mask: i32 = 0;
                            let mut mip_tier: i32 = 3;
                            for (unit, &slot_id) in tex_slots.iter().enumerate() {
                                gl.active_texture(WebGl2RenderingContext::TEXTURE0 + (unit as u32));
                                if slot_id != GPU_MATERIAL_NO_TEXTURE
                                    && let Some(res_tex) = res.textures.get(&slot_id)
                                {
                                    tex_mask |= 1i32 << unit;
                                    if unit == 0 {
                                        mip_tier = if res_tex.min_lod_clamp == 0 {
                                            0
                                        } else if res_tex.min_lod_clamp <= 2 {
                                            1
                                        } else {
                                            2
                                        };
                                    }
                                    gl.bind_texture(
                                        WebGl2RenderingContext::TEXTURE_2D,
                                        Some(&res_tex.tex),
                                    );
                                } else {
                                    gl.bind_texture(
                                        WebGl2RenderingContext::TEXTURE_2D,
                                        Some(&res.dummy_white_tex),
                                    );
                                }
                            }
                            let lod_mip_mask: i32 = i32::from(batch.get_lod_level() & 3)
                                | ((mip_tier & 255) << 8)
                                | ((tex_mask & 31) << 16);
                            if let Some(loc) = res.batch_params_loc.as_ref() {
                                gl.uniform4i(
                                    Some(loc),
                                    i32::from(pbr.get_debug_view_mode()),
                                    lod_mip_mask,
                                    light_count,
                                    mat_idx as i32,
                                );
                            }
                            if let Some(loc) = res.draw_offsets_loc.as_ref() {
                                gl.uniform4i(
                                    Some(loc),
                                    batch.get_base_vertex() as i32,
                                    batch.get_instance_start() as i32,
                                    morph_stride,
                                    batch.get_index_start() as i32,
                                );
                            }
                            gl.draw_elements_instanced_with_i32(
                                WebGl2RenderingContext::TRIANGLES,
                                batch.get_index_count() as i32,
                                WebGl2RenderingContext::UNSIGNED_INT,
                                (batch.get_index_start() as i32).saturating_mul(4),
                                batch.get_instance_count() as i32,
                            );
                        }
                        if alpha_active {
                            gl.disable(WebGl2RenderingContext::BLEND);
                            gl.depth_mask(true);
                        }
                        gl.active_texture(WebGl2RenderingContext::TEXTURE0);
                        gl.bind_vertex_array(None);
                        gl.disable(WebGl2RenderingContext::DEPTH_TEST);
                    }
                }
            }
        }
    }
    if use_scissor {
        gl.disable(WebGl2RenderingContext::SCISSOR_TEST);
    }
    if use_msaa && let Some(mfbo) = scene.scene_msaa_fbo.as_ref() {
        gl.bind_framebuffer(WebGl2RenderingContext::READ_FRAMEBUFFER, Some(mfbo));
        gl.bind_framebuffer(
            WebGl2RenderingContext::DRAW_FRAMEBUFFER,
            Some(&scene.scene_fbo),
        );
        gl.blit_framebuffer(
            blit_x0,
            blit_y0,
            blit_x1,
            blit_y1,
            blit_x0,
            blit_y0,
            blit_x1,
            blit_y1,
            WebGl2RenderingContext::COLOR_BUFFER_BIT,
            WebGl2RenderingContext::NEAREST,
        );
    }
    gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
}

/// Creates a sibling non-interactive WebGL2 tile `<canvas>` mounted alongside `parent_canvas` for tiled presentation above `GL_MAX_TEXTURE_SIZE`.
///
/// # Arguments
///
/// - `Option<&HtmlCanvasElement>` - Main foreground canvas whose parent element hosts sibling tile canvases.
/// - `u32` - Tile physical width in device pixels.
/// - `u32` - Tile physical height in device pixels.
///
/// # Returns
///
/// - `Option<WebGl2TileCanvas>` - Ready tile canvas with compiled instanced WebGL2 pipeline.
fn web_create_gl2_tile_canvas(
    parent_canvas: Option<&HtmlCanvasElement>,
    tile_w: u32,
    tile_h: u32,
) -> Option<WebGl2TileCanvas> {
    let win: Window = window()?;
    let doc: Document = win.document()?;
    let el: Element = doc.create_element(WEB_CANVAS_TAG).ok()?;
    let canvas: HtmlCanvasElement = el.dyn_into::<HtmlCanvasElement>().ok()?;
    canvas.set_width(tile_w.max(1));
    canvas.set_height(tile_h.max(1));
    drop(canvas.set_attribute(WEB_ATTR_CANVAS_ROLE, WEB_CANVAS_ROLE_TILE));
    if let Some(parent) =
        parent_canvas.and_then(|main_el: &HtmlCanvasElement| main_el.parent_element())
    {
        drop(parent.append_child(&canvas));
    } else if let Some(body) = doc.body() {
        drop(body.append_child(&canvas));
    }
    let gl_opts: Object = web_gl2_context_options();
    let raw_gl: Object = canvas
        .get_context_with_context_options(WEB_CONTEXT_WEBGL2, gl_opts.as_ref())
        .ok()
        .flatten()?;
    let gl2: WebGl2RenderingContext = raw_gl.dyn_into::<WebGl2RenderingContext>().ok()?;
    let instanced: WebGl2InstancedPipeline = web_init_gl2_instanced_pipeline(&gl2)?;
    Some(WebGl2TileCanvas {
        canvas,
        gl2,
        instanced,
        last_style_geom: (u32::MAX, u32::MAX, 0, 0, 0, 0),
    })
}

/// Renders `submission` onto one WebGL2 drawing buffer (`draw_w x draw_h`) at physical pixel origin `tile_origin`, executing GPU scene passes and Dual-Kawase blur natively on GPU.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Target WebGL2 context.
/// - `&mut WebGl2InstancedPipeline` - Instanced uber-shader pipeline owning atlases, blur FBOs, and lazy scene shaders.
/// - `&GpuFrameSubmission` - Direct-GPU frame payload.
/// - `(i32, i32)` - Active drawing buffer `(draw_w, draw_h)` in physical pixels.
/// - `(f32, f32)` - Physical pixel origin `(tile_origin_x, tile_origin_y)` of this surface slice.
/// - `(Option<&DirectGpuAtlasUpload>, u64, bool)` - Cached window R8 glyph atlas snapshot, revision, and incoming-frame flag.
/// - `(Option<&DirectGpuAtlasUpload>, u64, bool)` - Cached window RGBA8 image atlas snapshot, revision, and incoming-frame flag.
///
/// # Returns
///
/// - `(usize, u32)` - Tuple `(draw_calls, primitive_count)`.
fn web_draw_gl2_instanced_on_surface(
    gl: &WebGl2RenderingContext,
    pipe: &mut WebGl2InstancedPipeline,
    submission: &GpuFrameSubmission,
    draw_dims: (i32, i32),
    tile_origin: (f32, f32),
    glyph_cache: (Option<&DirectGpuAtlasUpload>, u64, bool),
    image_cache: (Option<&DirectGpuAtlasUpload>, u64, bool),
) -> (usize, u32) {
    let (draw_w, draw_h): (i32, i32) = draw_dims;
    let (tile_ox, tile_oy): (f32, f32) = tile_origin;
    let (glyph_snap, glyph_rev, glyph_incoming): (Option<&DirectGpuAtlasUpload>, u64, bool) =
        glyph_cache;
    let (image_snap, image_rev, image_incoming): (Option<&DirectGpuAtlasUpload>, u64, bool) =
        image_cache;
    if glyph_rev > 0
        && pipe.synced_glyph_r8_rev != glyph_rev
        && let Some(glyph_atlas) = glyph_snap
    {
        let incremental_ok: bool = glyph_incoming
            && pipe.synced_glyph_r8_rev > 0
            && pipe.synced_glyph_r8_rev.wrapping_add(1) == glyph_rev;
        let dirty_slice: &[PixelDirtyRect] = if incremental_ok {
            submission.get_glyph_dirty_rects().as_slice()
        } else {
            &[]
        };
        web_sync_gl2_atlas_texture(
            gl,
            pipe.glyph_r8_tex.as_ref(),
            (
                WebGl2RenderingContext::TEXTURE0,
                WebGl2RenderingContext::R8 as i32,
                WebGl2RenderingContext::RED,
                1,
                1,
            ),
            (&mut pipe.glyph_r8_w, &mut pipe.glyph_r8_h),
            glyph_atlas,
            dirty_slice,
        );
        pipe.synced_glyph_r8_rev = glyph_rev;
    }
    if image_rev > 0
        && pipe.synced_image_rgba8_rev != image_rev
        && let Some(image_atlas) = image_snap
    {
        let incremental_ok: bool = image_incoming
            && pipe.synced_image_rgba8_rev > 0
            && pipe.synced_image_rgba8_rev.wrapping_add(1) == image_rev;
        let dirty_slice: &[PixelDirtyRect] = if incremental_ok {
            submission.get_image_dirty_rects().as_slice()
        } else {
            &[]
        };
        web_sync_gl2_atlas_texture(
            gl,
            pipe.image_atlas_tex.as_ref(),
            (
                WebGl2RenderingContext::TEXTURE2,
                WebGl2RenderingContext::RGBA8 as i32,
                WebGl2RenderingContext::RGBA,
                4,
                4,
            ),
            (&mut pipe.image_atlas_w, &mut pipe.image_atlas_h),
            image_atlas,
            dirty_slice,
        );
        pipe.synced_image_rgba8_rev = image_rev;
    }
    let mut active_scene_tex: Option<WebGlTexture> = None;
    if let Some(scene_pass) = submission.gpu_scene_pass_ref()
        && let Some(uv_bounds) = web_scene_pass_tile_uv_bounds(submission, tile_origin, draw_dims)
    {
        if pipe.scene_gl.is_none() {
            pipe.scene_gl = web_init_gl2_scene_pipeline(gl);
        }
        if let Some(scene_gl) = pipe.scene_gl.as_mut() {
            web_execute_gl2_scene_pass(gl, scene_gl, pipe.max_tex_dim, scene_pass, uv_bounds);
            active_scene_tex = Some(scene_gl.scene_color_tex.clone());
        }
    }
    let has_blur_batches: bool = pipe.blur_program.is_some()
        && web_tile_has_backdrop_blur(submission, tile_origin, draw_dims);
    let use_blur_fbo: bool =
        has_blur_batches && web_ensure_gl2_blur_targets(gl, pipe, draw_w as u32, draw_h as u32);
    if use_blur_fbo {
        gl.bind_framebuffer(
            WebGl2RenderingContext::FRAMEBUFFER,
            pipe.blur_scene_fbo.as_ref(),
        );
    } else {
        gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
    }
    if let Some(tex) = pipe.glyph_r8_tex.as_ref() {
        gl.active_texture(WebGl2RenderingContext::TEXTURE0);
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(tex));
    }
    if let Some(tex) = pipe.glyph_rgba8_tex.as_ref() {
        gl.active_texture(WebGl2RenderingContext::TEXTURE1);
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(tex));
    }
    if let Some(tex) = pipe.image_atlas_tex.as_ref() {
        gl.active_texture(WebGl2RenderingContext::TEXTURE2);
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(tex));
    }
    if let Some(scene_tex) = active_scene_tex.as_ref() {
        gl.active_texture(WebGl2RenderingContext::TEXTURE3);
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(scene_tex));
    } else if let Some(tex) = pipe.external_tex.as_ref() {
        gl.active_texture(WebGl2RenderingContext::TEXTURE3);
        gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(tex));
    }
    let clear_color: Color = submission.get_clear_color();
    gl.viewport(0, 0, draw_w, draw_h);
    gl.disable(WebGl2RenderingContext::SCISSOR_TEST);
    gl.disable(WebGl2RenderingContext::DEPTH_TEST);
    gl.enable(WebGl2RenderingContext::BLEND);
    gl.blend_func_separate(
        WebGl2RenderingContext::SRC_ALPHA,
        WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
        WebGl2RenderingContext::ONE,
        WebGl2RenderingContext::ONE_MINUS_SRC_ALPHA,
    );
    gl.clear_color(
        f32::from(clear_color.get_red()) / 255.0,
        f32::from(clear_color.get_green()) / 255.0,
        f32::from(clear_color.get_blue()) / 255.0,
        f32::from(clear_color.get_alpha()) / 255.0,
    );
    gl.clear(WebGl2RenderingContext::COLOR_BUFFER_BIT);
    gl.use_program(Some(&pipe.program));
    if let Some(loc) = pipe.viewport_loc.as_ref() {
        gl.uniform2f(Some(loc), draw_w as f32, draw_h as f32);
    }
    if let Some(loc) = pipe.scroll_loc.as_ref() {
        gl.uniform2f(Some(loc), 0.0, 0.0);
    }
    if let Some(loc) = pipe.tile_origin_loc.as_ref() {
        gl.uniform2f(Some(loc), tile_ox, tile_oy);
    }
    pipe.instance_scratch.clear();
    pipe.batch_ranges_scratch.clear();
    for (batch_idx, batch) in submission.get_batches().iter().enumerate() {
        let prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
        if prims.is_empty() {
            continue;
        }
        let raw_sc: Rect = batch.get_scissor();
        let sc_x0: i32 = ((raw_sc.get_x() - tile_ox).floor() as i32).clamp(0, draw_w);
        let sc_y0: i32 = ((raw_sc.get_y() - tile_oy).floor() as i32).clamp(0, draw_h);
        let sc_x1: i32 = ((raw_sc.right() - tile_ox).ceil() as i32).clamp(0, draw_w);
        let sc_y1: i32 = ((raw_sc.bottom() - tile_oy).ceil() as i32).clamp(0, draw_h);
        if sc_x1 <= sc_x0 || sc_y1 <= sc_y0 {
            continue;
        }
        let prim_start: usize = pipe.instance_scratch.len();
        pipe.instance_scratch.extend_from_slice(prims);
        pipe.batch_ranges_scratch.push((
            batch_idx,
            prim_start,
            prims.len(),
            [sc_x0, sc_y0, sc_x1, sc_y1],
        ));
    }
    gl.bind_vertex_array(Some(&pipe.vao));
    gl.bind_buffer(
        WebGl2RenderingContext::ARRAY_BUFFER,
        Some(&pipe.instance_vbo),
    );
    if !pipe.instance_scratch.is_empty() {
        let total_byte_len: usize = pipe
            .instance_scratch
            .len()
            .saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
        // SAFETY: `GpuPrimitiveInstance` is `#[repr(C)]` 64 bytes with no uninitialized padding.
        let raw_bytes: &[u8] =
            unsafe { from_raw_parts(pipe.instance_scratch.as_ptr().cast::<u8>(), total_byte_len) };
        // SAFETY: `raw_bytes` stays valid and immovable in WASM linear memory for the synchronous buffer upload.
        let view: Uint8Array = unsafe { Uint8Array::view(raw_bytes) };
        if total_byte_len > pipe.instance_vbo_cap_bytes {
            pipe.instance_vbo_cap_bytes = total_byte_len.max(4096).next_power_of_two();
        }
        gl.buffer_data_with_i32(
            WebGl2RenderingContext::ARRAY_BUFFER,
            pipe.instance_vbo_cap_bytes as i32,
            WebGl2RenderingContext::STREAM_DRAW,
        );
        gl.buffer_sub_data_with_i32_and_array_buffer_view(
            WebGl2RenderingContext::ARRAY_BUFFER,
            0,
            view.as_ref(),
        );
    }
    let attribs: [Gles3InstanceAttribSpec; 5] = gles3_ui_instance_attribs();
    let mut draw_calls: usize = 0;
    let mut total_primitives: u32 = 0;
    let half_w: i32 = (draw_w / 2).max(1);
    let half_h: i32 = (draw_h / 2).max(1);
    let batches: &[GpuBatch] = submission.get_batches().as_slice();
    let range_count: usize = pipe.batch_ranges_scratch.len();
    for range_idx in 0..range_count {
        let (batch_idx, prim_start, prim_count, [sc_x0, sc_y0, sc_x1, sc_y1]): (
            usize,
            usize,
            usize,
            [i32; 4],
        ) = pipe.batch_ranges_scratch[range_idx];
        let batch: &GpuBatch = &batches[batch_idx];
        let prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
        let blur_prim_opt: Option<&GpuPrimitiveInstance> = if use_blur_fbo {
            prims.iter().find(|prim_item: &&GpuPrimitiveInstance| {
                prim_item.prim_kind() == PrimKind::BackdropBlur
            })
        } else {
            None
        };
        let is_blur_batch: bool = blur_prim_opt.is_some();
        if let Some(blur_prim) = blur_prim_opt
            && let (
                Some(bprog),
                Some(sfbo),
                Some(stex),
                Some(hfbo),
                Some(htex),
                Some(ffbo),
                Some(ftex),
            ) = (
                pipe.blur_program.as_ref(),
                pipe.blur_scene_fbo.as_ref(),
                pipe.blur_scene_tex.as_ref(),
                pipe.blur_half_fbo.as_ref(),
                pipe.blur_half_tex.as_ref(),
                pipe.blur_full_fbo.as_ref(),
                pipe.blur_full_tex.as_ref(),
            )
        {
            let blur_offset: f32 = blur_prim.backdrop_blur_offset();
            let clip_uv: [f32; 4] = blur_prim.backdrop_blur_clip_uv(
                (draw_w as f32, draw_h as f32),
                [tile_ox, tile_oy],
                true,
            );
            gl.disable(WebGl2RenderingContext::SCISSOR_TEST);
            gl.disable(WebGl2RenderingContext::BLEND);
            gl.bind_vertex_array(None);
            gl.use_program(Some(bprog));
            gl.active_texture(WebGl2RenderingContext::TEXTURE0);
            gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(hfbo));
            gl.viewport(0, 0, half_w, half_h);
            gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(stex));
            if let Some(loc) = pipe.blur_texel_loc.as_ref() {
                gl.uniform2f(
                    Some(loc),
                    1.0 / (draw_w.max(1) as f32),
                    1.0 / (draw_h.max(1) as f32),
                );
            }
            if let Some(loc) = pipe.blur_offset_loc.as_ref() {
                gl.uniform1f(Some(loc), blur_offset);
            }
            if let Some(loc) = pipe.blur_clip_uv_loc.as_ref() {
                gl.uniform4f(Some(loc), clip_uv[0], clip_uv[1], clip_uv[2], clip_uv[3]);
            }
            if let Some(loc) = pipe.blur_mode_loc.as_ref() {
                gl.uniform1i(Some(loc), 0);
            }
            gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 3);
            gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(ffbo));
            gl.viewport(0, 0, draw_w, draw_h);
            gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(htex));
            if let Some(loc) = pipe.blur_texel_loc.as_ref() {
                gl.uniform2f(Some(loc), 1.0 / (half_w as f32), 1.0 / (half_h as f32));
            }
            if let Some(loc) = pipe.blur_mode_loc.as_ref() {
                gl.uniform1i(Some(loc), 1);
            }
            gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 3);
            draw_calls = draw_calls.saturating_add(2);
            gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, Some(sfbo));
            gl.viewport(0, 0, draw_w, draw_h);
            gl.enable(WebGl2RenderingContext::BLEND);
            if let Some(r8_tex) = pipe.glyph_r8_tex.as_ref() {
                gl.active_texture(WebGl2RenderingContext::TEXTURE0);
                gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(r8_tex));
            }
            gl.active_texture(WebGl2RenderingContext::TEXTURE3);
            gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(ftex));
            gl.use_program(Some(&pipe.program));
            gl.bind_vertex_array(Some(&pipe.vao));
            gl.bind_buffer(
                WebGl2RenderingContext::ARRAY_BUFFER,
                Some(&pipe.instance_vbo),
            );
        }
        gl.enable(WebGl2RenderingContext::SCISSOR_TEST);
        gl.scissor(sc_x0, draw_h - sc_y1, sc_x1 - sc_x0, sc_y1 - sc_y0);
        if let Some(loc) = pipe.scroll_loc.as_ref() {
            let scroll: [f32; 2] = batch.get_scroll_offset();
            gl.uniform2f(Some(loc), scroll[0], scroll[1]);
        }
        let base_byte_off: i32 =
            (prim_start as i32).saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES as i32);
        if pipe.instance_vbo_base_off != base_byte_off {
            for spec in attribs.iter() {
                let offset: i32 = base_byte_off.saturating_add(spec.get_byte_offset() as i32);
                if spec.get_is_integer() {
                    gl.vertex_attrib_i_pointer_with_i32(
                        spec.get_location(),
                        spec.get_components(),
                        WebGl2RenderingContext::UNSIGNED_INT,
                        spec.get_stride(),
                        offset,
                    );
                } else {
                    gl.vertex_attrib_pointer_with_i32(
                        spec.get_location(),
                        spec.get_components(),
                        WebGl2RenderingContext::FLOAT,
                        false,
                        spec.get_stride(),
                        offset,
                    );
                }
            }
            pipe.instance_vbo_base_off = base_byte_off;
        }
        gl.draw_arrays_instanced(WebGl2RenderingContext::TRIANGLES, 0, 6, prim_count as i32);
        draw_calls = draw_calls.saturating_add(1);
        total_primitives = total_primitives.saturating_add(prim_count as u32);
        if is_blur_batch {
            gl.active_texture(WebGl2RenderingContext::TEXTURE3);
            if let Some(scene_tex) = active_scene_tex.as_ref() {
                gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(scene_tex));
            } else if let Some(ext_tex) = pipe.external_tex.as_ref() {
                gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(ext_tex));
            }
        }
    }
    gl.disable(WebGl2RenderingContext::SCISSOR_TEST);
    gl.bind_vertex_array(None);
    if use_blur_fbo && let Some(sfbo) = pipe.blur_scene_fbo.as_ref() {
        gl.bind_framebuffer(WebGl2RenderingContext::READ_FRAMEBUFFER, Some(sfbo));
        gl.bind_framebuffer(WebGl2RenderingContext::DRAW_FRAMEBUFFER, None);
        gl.blit_framebuffer(
            0,
            0,
            draw_w,
            draw_h,
            0,
            0,
            draw_w,
            draw_h,
            WebGl2RenderingContext::COLOR_BUFFER_BIT,
            WebGl2RenderingContext::NEAREST,
        );
        gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
    }
    (draw_calls, total_primitives)
}

/// Draws a full `GpuFrameSubmission` directly via WebGL2 `gl.draw_arrays_instanced(TRIANGLES, 0, 6, count)` with hardware blur, GPU scene passes, and multi-canvas tiling above `GL_MAX_TEXTURE_SIZE`.
///
/// # Arguments
///
/// - `&mut WebWindowRecord` - Active browser window record owning the WebGL2 context and `WebGl2InstancedPipeline`.
/// - `&GpuFrameSubmission` - Direct-GPU batches, clear color, scene pass, and incremental glyph/image atlas payloads.
///
/// # Returns
///
/// - `Result<Option<(usize, u32)>, PlatformError>` - `Ok(Some((draw_calls, primitive_count)))` on direct instanced GPU presentation, or `Ok(None)` when unsupported.
pub(crate) fn web_draw_gl2_instanced_submission(
    rec: &mut WebWindowRecord,
    submission: &GpuFrameSubmission,
) -> Result<Option<(usize, u32)>, PlatformError> {
    let WebWindowRecord {
        canvas,
        gl2,
        gl2_instanced,
        tiled_canvases,
        active_tile_grid,
        cached_glyph_r8_atlas,
        cached_glyph_r8_rev,
        cached_image_rgba8_atlas,
        cached_image_rgba8_rev,
        ..
    } = rec;
    let (Some(gl), Some(pipe)) = (gl2.as_ref(), gl2_instanced.as_mut()) else {
        return Ok(None);
    };
    let mut glyph_incoming: bool = false;
    if let Some(atlas) = submission.glyph_atlas_r8_ref() {
        let (prev_rev, prev_w, prev_h): (u64, u32, u32) =
            cached_glyph_r8_atlas
                .as_ref()
                .map_or((0, 0, 0), |prev: &DirectGpuAtlasUpload| {
                    (prev.get_revision(), prev.get_width(), prev.get_height())
                });
        if should_upload_atlas(
            prev_rev,
            prev_w,
            prev_h,
            atlas.get_revision(),
            atlas.get_width(),
            atlas.get_height(),
            submission.get_glyph_dirty_rects().as_slice(),
        ) {
            *cached_glyph_r8_atlas = Some(atlas.clone());
            *cached_glyph_r8_rev = cached_glyph_r8_rev.wrapping_add(1).max(1);
            glyph_incoming = true;
        }
    }
    let mut image_incoming: bool = false;
    if let Some(atlas) = submission.image_atlas_rgba8_ref() {
        let (prev_rev, prev_w, prev_h): (u64, u32, u32) =
            cached_image_rgba8_atlas
                .as_ref()
                .map_or((0, 0, 0), |prev: &DirectGpuAtlasUpload| {
                    (prev.get_revision(), prev.get_width(), prev.get_height())
                });
        if should_upload_atlas(
            prev_rev,
            prev_w,
            prev_h,
            atlas.get_revision(),
            atlas.get_width(),
            atlas.get_height(),
            submission.get_image_dirty_rects().as_slice(),
        ) {
            *cached_image_rgba8_atlas = Some(atlas.clone());
            *cached_image_rgba8_rev = cached_image_rgba8_rev.wrapping_add(1).max(1);
            image_incoming = true;
        }
    }
    let glyph_cache: (Option<&DirectGpuAtlasUpload>, u64, bool) = (
        cached_glyph_r8_atlas.as_ref(),
        *cached_glyph_r8_rev,
        glyph_incoming,
    );
    let image_cache: (Option<&DirectGpuAtlasUpload>, u64, bool) = (
        cached_image_rgba8_atlas.as_ref(),
        *cached_image_rgba8_rev,
        image_incoming,
    );
    let req_w: u32 = submission.get_width().max(1);
    let req_h: u32 = submission.get_height().max(1);
    let max_single_dim: u32 = pipe.max_tex_dim.clamp(256, WEB_GL2_MAX_SINGLE_SURFACE_DIM);
    let max_single_area: u64 = u64::from(max_single_dim)
        .saturating_mul(u64::from(max_single_dim))
        .max(65_536);
    let mut tile_limit: Option<(u32, u64)> = if req_w > max_single_dim || req_h > max_single_dim {
        Some((max_single_dim, max_single_area))
    } else {
        None
    };
    if tile_limit.is_none() {
        if let Some(el) = canvas.as_ref() {
            if el.width() != req_w {
                el.set_width(req_w);
            }
            if el.height() != req_h {
                el.set_height(req_h);
            }
        }
        let draw_w: i32 = gl.drawing_buffer_width();
        let draw_h: i32 = gl.drawing_buffer_height();
        if draw_w == (req_w as i32) && draw_h == (req_h as i32) {
            if !tiled_canvases.is_empty() {
                for tile_rec in tiled_canvases.drain(..) {
                    tile_rec.canvas.remove();
                }
            }
            web_sync_canvas_tiled_attr(canvas.as_ref(), active_tile_grid, 1, 1);
            let (draws, prims): (usize, u32) = web_draw_gl2_instanced_on_surface(
                gl,
                pipe,
                submission,
                (draw_w, draw_h),
                (0.0, 0.0),
                glyph_cache,
                image_cache,
            );
            return Ok(Some((draws, prims)));
        }
        let actual_w: u32 = (draw_w.max(256) as u32).min(max_single_dim);
        let actual_h: u32 = (draw_h.max(256) as u32).min(max_single_dim);
        let clamped_w: bool = draw_w < (req_w as i32);
        let clamped_h: bool = draw_h < (req_h as i32);
        let safe_axis: u32 = if clamped_w && clamped_h {
            actual_w.max(actual_h).min(max_single_dim).max(256)
        } else if clamped_w {
            actual_w.max(256)
        } else if clamped_h {
            actual_h.max(256)
        } else {
            actual_w.min(actual_h).max(256)
        };
        let safe_area: u64 = u64::from(actual_w)
            .saturating_mul(u64::from(actual_h))
            .max(65_536);
        tile_limit = Some((safe_axis, safe_area));
    }
    let (max_tile_axis, max_tile_area): (u32, u64) =
        tile_limit.unwrap_or((max_single_dim, max_single_area));
    let plan: TiledSurfacePlan =
        ViewportMetrics::from_exact(f64::from(req_w), f64::from(req_h), req_w, req_h, 1.0)
            .plan_tiled_surface(SurfaceTileLimit::new(max_tile_axis, max_tile_area));
    let tiles: &[SurfaceTileRect] = plan.get_tiles().as_slice();
    if tiles.is_empty() {
        return Ok(None);
    }
    while tiled_canvases.len() > tiles.len() {
        if let Some(extra) = tiled_canvases.pop() {
            extra.canvas.remove();
        }
    }
    for tile in tiles.iter().skip(tiled_canvases.len()) {
        let Some(created) = web_create_gl2_tile_canvas(
            canvas.as_ref(),
            tile.get_physical_width(),
            tile.get_physical_height(),
        ) else {
            for existing in tiled_canvases.drain(..) {
                existing.canvas.remove();
            }
            web_sync_canvas_tiled_attr(canvas.as_ref(), active_tile_grid, 1, 1);
            return Ok(None);
        };
        tiled_canvases.push(created);
    }
    web_sync_canvas_tiled_attr(
        canvas.as_ref(),
        active_tile_grid,
        plan.get_columns(),
        plan.get_rows(),
    );
    let inv_req_w: f64 = 100.0 / f64::from(req_w);
    let inv_req_h: f64 = 100.0 / f64::from(req_h);
    let mut total_draws: usize = 0;
    let mut total_prims: u32 = 0;
    for (tile, tile_rec) in tiles.iter().zip(tiled_canvases.iter_mut()) {
        let tw: u32 = tile.get_physical_width().max(1);
        let th: u32 = tile.get_physical_height().max(1);
        if tile_rec.canvas.width() != tw {
            tile_rec.canvas.set_width(tw);
        }
        if tile_rec.canvas.height() != th {
            tile_rec.canvas.set_height(th);
        }
        let tile_geom: (u32, u32, u32, u32, u32, u32) = (
            tile.get_physical_x(),
            tile.get_physical_y(),
            tw,
            th,
            req_w,
            req_h,
        );
        if tile_rec.last_style_geom != tile_geom {
            let left_pct: f64 = f64::from(tile.get_physical_x()) * inv_req_w;
            let top_pct: f64 = f64::from(tile.get_physical_y()) * inv_req_h;
            let width_pct: f64 = f64::from(tw) * inv_req_w;
            let height_pct: f64 = f64::from(th) * inv_req_h;
            let tile_style: String = format!(
                "{WEB_TILE_CANVAS_STYLE_PREFIX}left:{left_pct:.4}%;top:{top_pct:.4}%;width:{width_pct:.4}%;height:{height_pct:.4}%;"
            );
            drop(tile_rec.canvas.set_attribute(WEB_ATTR_STYLE, &tile_style));
            tile_rec.last_style_geom = tile_geom;
        }
        let draw_w: i32 = tile_rec.gl2.drawing_buffer_width().max(1);
        let draw_h: i32 = tile_rec.gl2.drawing_buffer_height().max(1);
        let (draws, prims): (usize, u32) = web_draw_gl2_instanced_on_surface(
            &tile_rec.gl2,
            &mut tile_rec.instanced,
            submission,
            (draw_w, draw_h),
            (tile.get_physical_x() as f32, tile.get_physical_y() as f32),
            glyph_cache,
            image_cache,
        );
        total_draws = total_draws.saturating_add(draws);
        total_prims = total_prims.saturating_add(prims);
    }
    Ok(Some((total_draws, total_prims)))
}

/// Packs a partial dirty sub-rectangle of `framebuffer` into tightly contiguous RGBA8 bytes.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `u32` - Inclusive left pixel coordinate.
/// - `u32` - Inclusive top pixel coordinate.
/// - `u32` - Sub-rectangle width in pixels.
/// - `u32` - Sub-rectangle height in pixels.
/// - `&mut Vec<u8>` - Reusable destination staging buffer cleared and filled in place.
fn web_pack_rgba_subrect_into(
    framebuffer: &Framebuffer,
    x0: u32,
    y0: u32,
    width: u32,
    height: u32,
    out: &mut Vec<u8>,
) {
    let fb_w: usize = framebuffer.get_width() as usize;
    let src: &[u8] = framebuffer.get_pixels().as_slice();
    let row_bytes: usize = (width as usize).saturating_mul(4);
    let needed: usize = row_bytes.saturating_mul(height as usize);
    out.clear();
    if out.capacity() < needed {
        out.reserve(needed - out.capacity());
    }
    let end_y: u32 = y0.saturating_add(height);
    for row in y0..end_y {
        let start: usize = (row as usize)
            .saturating_mul(fb_w)
            .saturating_add(x0 as usize)
            .saturating_mul(4);
        let end: usize = start.saturating_add(row_bytes);
        if end <= src.len() {
            out.extend_from_slice(&src[start..end]);
        }
    }
}

/// Uploads full or dirty sub-rectangle RGBA8 pixels directly from WASM linear memory (`precision highp float` + `texelFetch`, `GpuUpload` path with `cpu_mirror_active = true`) and returns the exact uploaded byte count.
///
/// # Arguments
///
/// - `&mut WebWindowRecord` - Browser window record holding the WebGL2 context, program, resident texture, and canvas.
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `DamageRegion` - Damaged physical pixel region.
///
/// # Returns
///
/// - `Result<Option<u64>, PlatformError>` - `Ok(Some(upload_bytes))` when presented via WebGL2 upload; `Ok(None)` when no WebGL2 pipeline is bound.
pub(crate) fn web_present_gl2_region(
    rec: &mut WebWindowRecord,
    framebuffer: &Framebuffer,
    damage: DamageRegion,
) -> Result<Option<u64>, PlatformError> {
    if web_reconcile_gl2_context(rec) == WebGl2ContextHealth::Lost {
        return Err(PlatformError::SurfaceError(
            ERR_WEB_GL2_CONTEXT_LOST.to_string(),
        ));
    }
    let WebWindowRecord {
        canvas,
        gl2,
        gl2_program,
        gl2_texture,
        gl2_view_loc,
        gl2_max_tex_dim,
        gl2_tex_width,
        gl2_tex_height,
        active_tile_grid,
        presentation_mode,
        ..
    } = rec;
    let (Some(gl), Some(program), Some(texture)) =
        (gl2.as_ref(), gl2_program.as_ref(), gl2_texture.as_ref())
    else {
        return Ok(None);
    };
    let fb_w: u32 = framebuffer.get_width();
    let fb_h: u32 = framebuffer.get_height();
    if fb_w == 0 || fb_h == 0 {
        return Ok(Some(0));
    }
    let pixels: &[u8] = framebuffer.get_pixels().as_slice();
    let required_bytes: usize = (fb_w as usize)
        .saturating_mul(fb_h as usize)
        .saturating_mul(4);
    if pixels.len() < required_bytes {
        return Err(PlatformError::SurfaceError(
            ERR_WEB_PRESENT_FAILED.to_string(),
        ));
    }
    let max_tex_dim: u32 = (*gl2_max_tex_dim).max(1024);
    if fb_w > max_tex_dim || fb_h > max_tex_dim {
        return Ok(None);
    }
    let mut drawing_resized: bool =
        gl.drawing_buffer_width() != (fb_w as i32) || gl.drawing_buffer_height() != (fb_h as i32);
    if drawing_resized && let Some(el) = canvas.as_ref() {
        if el.width() != fb_w {
            el.set_width(fb_w);
        }
        if el.height() != fb_h {
            el.set_height(fb_h);
        }
        drawing_resized = true;
    }
    if gl.drawing_buffer_width() != (fb_w as i32) || gl.drawing_buffer_height() != (fb_h as i32) {
        return Ok(None);
    }
    web_sync_canvas_tiled_attr(canvas.as_ref(), active_tile_grid, 1, 1);
    let tex_dims_changed: bool = *gl2_tex_width != fb_w || *gl2_tex_height != fb_h;
    let mode_switched: bool = *presentation_mode != WebPresentationMode::GpuUpload;
    let resolved_rect: Option<Rect> = damage.resolve(fb_w, fb_h);
    if resolved_rect.is_none() && !drawing_resized && !tex_dims_changed && !mode_switched {
        return Ok(Some(0));
    }
    gl.active_texture(WebGl2RenderingContext::TEXTURE0);
    gl.bind_texture(WebGl2RenderingContext::TEXTURE_2D, Some(texture));
    web_configure_gl2_unpack_state(gl);
    let geom_dirty: bool = drawing_resized || tex_dims_changed;
    let surface_dirty: bool = geom_dirty || mode_switched;
    let needs_full_upload: bool = damage.get_full_damage() || surface_dirty;
    let mut upload_bytes: u64 = 0;
    if needs_full_upload {
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_ROW_LENGTH, 0);
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_PIXELS, 0);
        gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_ROWS, 0);
        // SAFETY: `pixels` stays valid and immovable in WASM linear memory for the synchronous WebGL2 upload call.
        let view: Uint8Array = unsafe { Uint8Array::view(pixels) };
        if tex_dims_changed {
            gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_array_buffer_view(
                WebGl2RenderingContext::TEXTURE_2D,
                0,
                WebGl2RenderingContext::RGBA8 as i32,
                fb_w as i32,
                fb_h as i32,
                0,
                WebGl2RenderingContext::RGBA,
                WebGl2RenderingContext::UNSIGNED_BYTE,
                Some(view.as_ref()),
            )
            .map_err(|_: JsValue| {
                PlatformError::SurfaceError(ERR_WEB_PRESENT_FAILED.to_string())
            })?;
            *gl2_tex_width = fb_w;
            *gl2_tex_height = fb_h;
        } else {
            gl.tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_array_buffer_view(
                WebGl2RenderingContext::TEXTURE_2D,
                0,
                0,
                0,
                fb_w as i32,
                fb_h as i32,
                WebGl2RenderingContext::RGBA,
                WebGl2RenderingContext::UNSIGNED_BYTE,
                Some(view.as_ref()),
            )
            .map_err(|_: JsValue| {
                PlatformError::SurfaceError(ERR_WEB_PRESENT_FAILED.to_string())
            })?;
        }
        upload_bytes = required_bytes as u64;
    } else if let Some(rect) = resolved_rect {
        let x0: u32 = (rect.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (rect.get_y().floor().max(0.0) as u32).min(fb_h);
        let x1: u32 = (rect.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (rect.bottom().ceil().max(0.0) as u32).min(fb_h);
        if x1 > x0 && y1 > y0 {
            let rw: u32 = x1 - x0;
            let rh: u32 = y1 - y0;
            gl.pixel_storei(WebGl2RenderingContext::UNPACK_ROW_LENGTH, fb_w as i32);
            gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_PIXELS, x0 as i32);
            gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_ROWS, y0 as i32);
            // SAFETY: `pixels` stays valid and immovable in WASM linear memory for the synchronous WebGL2 upload call.
            let view: Uint8Array = unsafe { Uint8Array::view(pixels) };
            let upload_res: Result<(), JsValue> = gl
                .tex_sub_image_2d_with_i32_and_i32_and_u32_and_type_and_opt_array_buffer_view(
                    WebGl2RenderingContext::TEXTURE_2D,
                    0,
                    x0 as i32,
                    y0 as i32,
                    rw as i32,
                    rh as i32,
                    WebGl2RenderingContext::RGBA,
                    WebGl2RenderingContext::UNSIGNED_BYTE,
                    Some(view.as_ref()),
                );
            gl.pixel_storei(WebGl2RenderingContext::UNPACK_ROW_LENGTH, 0);
            gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_PIXELS, 0);
            gl.pixel_storei(WebGl2RenderingContext::UNPACK_SKIP_ROWS, 0);
            upload_res.map_err(|_: JsValue| {
                PlatformError::SurfaceError(ERR_WEB_PRESENT_FAILED.to_string())
            })?;
            upload_bytes = u64::from(rw)
                .saturating_mul(u64::from(rh))
                .saturating_mul(4);
        }
    }
    gl.bind_framebuffer(WebGl2RenderingContext::FRAMEBUFFER, None);
    gl.bind_vertex_array(None);
    gl.disable(WebGl2RenderingContext::SCISSOR_TEST);
    gl.disable(WebGl2RenderingContext::BLEND);
    gl.disable(WebGl2RenderingContext::DEPTH_TEST);
    let draw_w: i32 = gl.drawing_buffer_width().max(1);
    let draw_h: i32 = gl.drawing_buffer_height().max(1);
    gl.viewport(0, 0, draw_w, draw_h);
    gl.use_program(Some(program));
    if let Some(loc) = gl2_view_loc.as_ref() {
        gl.uniform2f(Some(loc), draw_w as f32, draw_h as f32);
    }
    gl.draw_arrays(WebGl2RenderingContext::TRIANGLES, 0, 3);
    Ok(Some(upload_bytes))
}

/// Blits only the damaged physical rectangle of an RGBA8 `Framebuffer` onto a browser `CanvasRenderingContext2d` (`Software`, `cpu_mirror_active = true`), auto-syncing `<canvas>` backing-store dimensions when resized, and returns exact uploaded bytes.
///
/// # Arguments
///
/// - `Option<&HtmlCanvasElement>` - Backing `<canvas>` element synchronized to `(fb_w, fb_h)` before blitting.
/// - `&CanvasRenderingContext2d` - Browser 2D rendering context.
/// - `&Framebuffer` - Rendered RGBA8 framebuffer.
/// - `DamageRegion` - Damaged pixel region to copy into the canvas.
///
/// # Returns
///
/// - `Result<u64, PlatformError>` - Exact pixel bytes copied via `putImageData`.
pub(crate) fn web_present_image_data_region(
    canvas: Option<&HtmlCanvasElement>,
    ctx2d: &CanvasRenderingContext2d,
    framebuffer: &Framebuffer,
    damage: DamageRegion,
) -> Result<u64, PlatformError> {
    let fb_w: u32 = framebuffer.get_width();
    let fb_h: u32 = framebuffer.get_height();
    if fb_w == 0 || fb_h == 0 {
        return Ok(0);
    }
    let required_bytes: usize = (fb_w as usize)
        .saturating_mul(fb_h as usize)
        .saturating_mul(4);
    if framebuffer.get_pixels().len() < required_bytes {
        return Ok(0);
    }
    let mut backing_resized: bool = false;
    if let Some(el) = canvas {
        if el.width() != fb_w {
            el.set_width(fb_w);
            backing_resized = true;
        }
        if el.height() != fb_h {
            el.set_height(fb_h);
            backing_resized = true;
        }
    }
    let effective_damage: DamageRegion = if backing_resized {
        DamageRegion::full()
    } else {
        damage
    };
    let Some(rect) = effective_damage.resolve(fb_w, fb_h) else {
        return Ok(0);
    };
    if effective_damage.get_full_damage()
        && fb_w <= WEB_TILED_BLIT_CHUNK_DIM
        && fb_h <= WEB_TILED_BLIT_CHUNK_DIM
    {
        let pixels: &[u8] = framebuffer.get_pixels().as_slice();
        let clamped: Clamped<&[u8]> = Clamped(pixels);
        let img: ImageData = ImageData::new_with_u8_clamped_array_and_sh(clamped, fb_w, fb_h)
            .map_err(|_: JsValue| {
                PlatformError::SurfaceError(ERR_WEB_PRESENT_FAILED.to_string())
            })?;
        ctx2d.put_image_data(&img, 0.0, 0.0).map_err(|_: JsValue| {
            PlatformError::SurfaceError(ERR_WEB_PRESENT_FAILED.to_string())
        })?;
        Ok(pixels.len() as u64)
    } else {
        let (x0, y0, x1, y1): (u32, u32, u32, u32) = if effective_damage.get_full_damage() {
            (0, 0, fb_w, fb_h)
        } else {
            (
                (rect.get_x().floor().max(0.0) as u32).min(fb_w),
                (rect.get_y().floor().max(0.0) as u32).min(fb_h),
                (rect.right().ceil().max(0.0) as u32).min(fb_w),
                (rect.bottom().ceil().max(0.0) as u32).min(fb_h),
            )
        };
        if x1 <= x0 || y1 <= y0 {
            return Ok(0);
        }
        let mut total_copied: u64 = 0;
        let mut tile_y: u32 = y0;
        while tile_y < y1 {
            let tile_h: u32 = (y1 - tile_y).min(WEB_TILED_BLIT_CHUNK_DIM);
            let mut tile_x: u32 = x0;
            while tile_x < x1 {
                let tile_w: u32 = (x1 - tile_x).min(WEB_TILED_BLIT_CHUNK_DIM);
                let (img, copied_bytes): (ImageData, u64) = WEB_SUBRECT_SCRATCH.with(
                    |cell: &RefCell<Vec<u8>>| -> Result<(ImageData, u64), PlatformError> {
                        let Ok(mut sub) = cell.try_borrow_mut() else {
                            return Err(PlatformError::SurfaceError(
                                ERR_WEB_PRESENT_FAILED.to_string(),
                            ));
                        };
                        web_pack_rgba_subrect_into(
                            framebuffer,
                            tile_x,
                            tile_y,
                            tile_w,
                            tile_h,
                            &mut sub,
                        );
                        let copied_bytes: u64 = sub.len() as u64;
                        let clamped: Clamped<&[u8]> = Clamped(sub.as_slice());
                        let img_res: Result<ImageData, JsValue> =
                            ImageData::new_with_u8_clamped_array_and_sh(clamped, tile_w, tile_h);
                        drop(sub);
                        let img: ImageData = img_res.map_err(|_: JsValue| {
                            PlatformError::SurfaceError(ERR_WEB_PRESENT_FAILED.to_string())
                        })?;
                        Ok((img, copied_bytes))
                    },
                )?;
                ctx2d
                    .put_image_data(&img, tile_x as f64, tile_y as f64)
                    .map_err(|_: JsValue| {
                        PlatformError::SurfaceError(ERR_WEB_PRESENT_FAILED.to_string())
                    })?;
                total_copied = total_copied.saturating_add(copied_bytes);
                tile_x = tile_x.saturating_add(tile_w);
            }
            tile_y = tile_y.saturating_add(tile_h);
        }
        Ok(total_copied)
    }
}

/// Reads an optional finite numeric property from a JS object via `Reflect::get`.
///
/// # Arguments
///
/// - `&JsValue` - Target JS object.
/// - `&str` - Property name.
///
/// # Returns
///
/// - `Option<f32>` - Finite `f32` value when present and numeric.
fn web_read_opt_f32(target: &JsValue, key: &str) -> Option<f32> {
    let val: JsValue = Reflect::get(target, &JsValue::from_str(key)).ok()?;
    let num: f64 = val.as_f64()?;
    if num.is_finite() {
        Some(num as f32)
    } else {
        None
    }
}

/// Reads a 3-component `(x, y, z)` vector from a nested JS property (such as `accelerationIncludingGravity`).
///
/// # Arguments
///
/// - `&JsValue` - Parent DOM event object.
/// - `&str` - Nested vector property name.
///
/// # Returns
///
/// - `Option<[f32; 3]>` - Vector when the nested object is non-null and carries at least one finite axis.
fn web_read_vec3_prop(event_val: &JsValue, prop: &str) -> Option<[f32; 3]> {
    let sub: JsValue = Reflect::get(event_val, &JsValue::from_str(prop)).ok()?;
    if sub.is_null() || sub.is_undefined() {
        return None;
    }
    let ox: Option<f32> = web_read_opt_f32(&sub, WEB_PROP_AXIS_X);
    let oy: Option<f32> = web_read_opt_f32(&sub, WEB_PROP_AXIS_Y);
    let oz: Option<f32> = web_read_opt_f32(&sub, WEB_PROP_AXIS_Z);
    if ox.is_none() && oy.is_none() && oz.is_none() {
        return None;
    }
    Some([ox.unwrap_or(0.0), oy.unwrap_or(0.0), oz.unwrap_or(0.0)])
}

/// Reads `DeviceMotionEvent.rotationRate` (`beta`->X, `gamma`->Y, `alpha`->Z) converted from `deg/s` into `rad/s`.
///
/// # Arguments
///
/// - `&JsValue` - `DeviceMotionEvent` JS object.
///
/// # Returns
///
/// - `[f32; 3]` - Device-frame angular velocity `[wx, wy, wz]` in `rad/s`.
fn web_read_rotation_rate_rad(event_val: &JsValue) -> [f32; 3] {
    let Ok(sub) = Reflect::get(event_val, &JsValue::from_str(WEB_PROP_ROTATION_RATE)) else {
        return [0.0, 0.0, 0.0];
    };
    if sub.is_null() || sub.is_undefined() {
        return [0.0, 0.0, 0.0];
    }
    let alpha_dps: f32 = web_read_opt_f32(&sub, WEB_PROP_ALPHA).unwrap_or(0.0);
    let beta_dps: f32 = web_read_opt_f32(&sub, WEB_PROP_BETA).unwrap_or(0.0);
    let gamma_dps: f32 = web_read_opt_f32(&sub, WEB_PROP_GAMMA).unwrap_or(0.0);
    [
        beta_dps * WEB_DEG_TO_RAD,
        gamma_dps * WEB_DEG_TO_RAD,
        alpha_dps * WEB_DEG_TO_RAD,
    ]
}

/// Queries the active browser screen rotation angle in degrees (`0`, `90`, `180`, `270`) from `screen.orientation.angle` with legacy `window.orientation` fallback.
///
/// # Returns
///
/// - `i32` - Normalized screen rotation angle in degrees.
#[must_use]
pub(crate) fn web_screen_orientation_angle_deg() -> i32 {
    let Some(win) = window() else {
        return 0;
    };
    if let Ok(screen_val) = Reflect::get(win.as_ref(), &JsValue::from_str(WEB_PROP_SCREEN))
        && !screen_val.is_null()
        && !screen_val.is_undefined()
        && let Ok(orient_val) = Reflect::get(&screen_val, &JsValue::from_str(WEB_PROP_ORIENTATION))
        && !orient_val.is_null()
        && !orient_val.is_undefined()
        && let Some(angle) = web_read_opt_f32(&orient_val, WEB_PROP_ANGLE)
    {
        return angle.round() as i32;
    }
    if let Some(legacy_angle) = web_read_opt_f32(win.as_ref(), WEB_PROP_ORIENTATION) {
        return legacy_angle.round() as i32;
    }
    0
}

/// Returns current browser monotonic timestamp in nanoseconds via `window.performance.now()`.
///
/// # Returns
///
/// - `u64` - Monotonic timestamp in nanoseconds (`0` when unavailable).
#[must_use]
fn web_monotonic_now_ns() -> u64 {
    window()
        .and_then(|win: Window| win.performance())
        .map(|perf: Performance| (perf.now().max(0.0) * 1_000_000.0) as u64)
        .unwrap_or(0)
}

/// Processes a browser `deviceorientation` event and updates the thread-local gravity orientation reference.
///
/// # Arguments
///
/// - `&JsValue` - Incoming DOM `DeviceOrientationEvent`.
fn web_handle_device_orientation(ev_val: &JsValue) {
    let Some(beta_deg) = web_read_opt_f32(ev_val, WEB_PROP_BETA) else {
        return;
    };
    let Some(gamma_deg) = web_read_opt_f32(ev_val, WEB_PROP_GAMMA) else {
        return;
    };
    let alpha_deg: f32 = web_read_opt_f32(ev_val, WEB_PROP_ALPHA).unwrap_or(0.0);
    let blue_val: f32 = beta_deg * WEB_DEG_TO_RAD;
    let green_val: f32 = gamma_deg * WEB_DEG_TO_RAD;
    let yaw_rad: f32 = alpha_deg * WEB_DEG_TO_RAD;
    let g_dev: [f32; 3] = [
        STANDARD_GRAVITY_MPS2 * blue_val.cos() * green_val.sin(),
        -STANDARD_GRAVITY_MPS2 * blue_val.sin(),
        -STANDARD_GRAVITY_MPS2 * blue_val.cos() * green_val.cos(),
    ];
    let angle_deg: i32 = web_screen_orientation_angle_deg();
    let ts_ns: u64 = web_monotonic_now_ns();
    WEB_DEVICE_MOTION_STATE.with(|cell: &RefCell<WebDeviceMotionState>| {
        if let Ok(mut node_style) = cell.try_borrow_mut() {
            node_style.set_orient_gravity_dev(Some(g_dev));
            node_style.set_last_yaw_rad(yaw_rad);
            if !node_style.get_has_motion_event() {
                let mut sample: DeviceMotionSample = DeviceMotionSample::from_device_axes(
                    g_dev,
                    [0.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0],
                    angle_deg,
                    ts_ns,
                );
                sample.set_yaw_rad(yaw_rad);
                node_style.set_pending_sample(sample);
                node_style.set_has_pending_sample(true);
            }
        }
    });
}

/// Applies a smooth symmetric deadzone `dz` to a single sensor channel so MEMS stationary noise maps cleanly to `0.0`.
///
/// # Arguments
///
/// - `f32` - Raw finite sensor reading.
/// - `f32` - Positive deadzone threshold.
///
/// # Returns
///
/// - `f32` - Deadzone-filtered value preserving sign and smooth continuity above `dz`.
#[inline(always)]
#[must_use]
fn web_apply_sensor_deadzone(item_val: f32, dz: f32) -> f32 {
    if !item_val.is_finite() {
        return 0.0;
    }
    let abs_v: f32 = item_val.abs();
    if abs_v <= dz {
        0.0
    } else {
        item_val.signum() * (abs_v - dz)
    }
}

/// Processes a browser `devicemotion` event, fuses gravity, linear acceleration, and gyroscope rate into screen-aligned coordinates.
///
/// # Arguments
///
/// - `&JsValue` - Incoming DOM `DeviceMotionEvent`.
fn web_handle_device_motion(ev_val: &JsValue) {
    let accel_incl: Option<[f32; 3]> = web_read_vec3_prop(ev_val, WEB_PROP_ACCEL_INCLUDING_GRAVITY);
    let accel_lin: Option<[f32; 3]> = web_read_vec3_prop(ev_val, WEB_PROP_ACCELERATION);
    let raw_gyro: [f32; 3] = web_read_rotation_rate_rad(ev_val);
    let gyro_dev: [f32; 3] = [
        web_apply_sensor_deadzone(raw_gyro[0], WEB_GYRO_DEADZONE_RAD_S),
        web_apply_sensor_deadzone(raw_gyro[1], WEB_GYRO_DEADZONE_RAD_S),
        web_apply_sensor_deadzone(raw_gyro[2], WEB_GYRO_DEADZONE_RAD_S),
    ];
    let angle_deg: i32 = web_screen_orientation_angle_deg();
    let ts_ns: u64 = web_monotonic_now_ns();
    WEB_DEVICE_MOTION_STATE.with(|cell: &RefCell<WebDeviceMotionState>| {
        if let Ok(mut node_style) = cell.try_borrow_mut() {
            let first_motion: bool = !node_style.get_has_motion_event();
            let mut g_dev_opt: Option<[f32; 3]> = None;
            let mut lin_dev: [f32; 3] = [0.0, 0.0, 0.0];
            if let Some(ag) = accel_incl {
                node_style.set_has_motion_event(true);
                let (raw_g_unsmoothed, raw_lin): ([f32; 3], [f32; 3]) = if let Some(al) = accel_lin
                {
                    ([ag[0] - al[0], ag[1] - al[1], ag[2] - al[2]], al)
                } else {
                    let prev: [f32; 3] = node_style.get_filtered_gravity_dev().unwrap_or(ag);
                    let alpha_val: f32 = WEB_GRAVITY_LPF_ALPHA;
                    let filt: [f32; 3] = [
                        prev[0] * (1.0 - alpha_val) + ag[0] * alpha_val,
                        prev[1] * (1.0 - alpha_val) + ag[1] * alpha_val,
                        prev[2] * (1.0 - alpha_val) + ag[2] * alpha_val,
                    ];
                    node_style.set_filtered_gravity_dev(Some(filt));
                    (filt, [ag[0] - filt[0], ag[1] - filt[1], ag[2] - filt[2]])
                };
                let prev_g: [f32; 3] = node_style
                    .get_filtered_gravity_dev()
                    .unwrap_or(raw_g_unsmoothed);
                let dg2: f32 = (raw_g_unsmoothed[0] - prev_g[0]).powi(2)
                    + (raw_g_unsmoothed[1] - prev_g[1]).powi(2)
                    + (raw_g_unsmoothed[2] - prev_g[2]).powi(2);
                let lpf_a: f32 = if dg2 < 0.09 { 0.18 } else { 0.65 };
                let raw_g: [f32; 3] = [
                    prev_g[0] * (1.0 - lpf_a) + raw_g_unsmoothed[0] * lpf_a,
                    prev_g[1] * (1.0 - lpf_a) + raw_g_unsmoothed[1] * lpf_a,
                    prev_g[2] * (1.0 - lpf_a) + raw_g_unsmoothed[2] * lpf_a,
                ];
                node_style.set_filtered_gravity_dev(Some(raw_g));
                if let Some(og) = node_style.get_orient_gravity_dev() {
                    let dot: f32 = raw_g[0] * og[0] + raw_g[1] * og[1] + raw_g[2] * og[2];
                    if dot > WEB_GRAVITY_SIGN_DOT_THRESHOLD {
                        node_style.set_gravity_sign(1.0);
                    } else if dot < -WEB_GRAVITY_SIGN_DOT_THRESHOLD {
                        node_style.set_gravity_sign(-1.0);
                    }
                } else if first_motion && raw_g[1].abs() > 4.2 {
                    node_style.set_gravity_sign(if raw_g[1] < 0.0 { 1.0 } else { -1.0 });
                }
                let source_val: f32 = node_style.get_gravity_sign();
                g_dev_opt = Some([
                    raw_g[0] * source_val,
                    raw_g[1] * source_val,
                    raw_g[2] * source_val,
                ]);
                let lin_sign: f32 = if source_val > 0.0 { -1.0 } else { 1.0 };
                lin_dev = [
                    web_apply_sensor_deadzone(
                        raw_lin[0] * lin_sign,
                        WEB_LINEAR_ACCEL_DEADZONE_MPS2,
                    ),
                    web_apply_sensor_deadzone(
                        raw_lin[1] * lin_sign,
                        WEB_LINEAR_ACCEL_DEADZONE_MPS2,
                    ),
                    web_apply_sensor_deadzone(
                        raw_lin[2] * lin_sign,
                        WEB_LINEAR_ACCEL_DEADZONE_MPS2,
                    ),
                ];
            } else if let Some(og) = node_style.get_orient_gravity_dev() {
                g_dev_opt = Some(og);
                if let Some(al) = accel_lin {
                    lin_dev = [
                        web_apply_sensor_deadzone(al[0], WEB_LINEAR_ACCEL_DEADZONE_MPS2),
                        web_apply_sensor_deadzone(al[1], WEB_LINEAR_ACCEL_DEADZONE_MPS2),
                        web_apply_sensor_deadzone(al[2], WEB_LINEAR_ACCEL_DEADZONE_MPS2),
                    ];
                }
            }
            if let Some(g_dev) = g_dev_opt {
                let mut sample: DeviceMotionSample = DeviceMotionSample::from_device_axes(
                    g_dev, lin_dev, gyro_dev, angle_deg, ts_ns,
                );
                sample.set_yaw_rad(node_style.get_last_yaw_rad());
                node_style.set_pending_sample(sample);
                node_style.set_has_pending_sample(true);
            }
        }
    });
}

/// Attaches browser `devicemotion` and `deviceorientation` listeners once onto `window` so `WebPlatform::poll_events` emits screen-aligned `SystemEvent::DeviceMotion` samples.
///
/// # Returns
///
/// - `bool` - `true` when browser motion listeners are attached and ready.
pub(crate) fn web_attach_device_motion_listeners() -> bool {
    let already: bool = WEB_DEVICE_MOTION_STATE.with(|cell: &RefCell<WebDeviceMotionState>| {
        cell.try_borrow()
            .map(|node_style: Ref<'_, WebDeviceMotionState>| node_style.get_listeners_attached())
            .unwrap_or(false)
    });
    if already {
        return true;
    }
    let Some(win) = window() else {
        return false;
    };
    let on_motion: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|ui_event: JsValue| {
        web_handle_device_motion(&ui_event);
    }) as Box<dyn FnMut(JsValue)>);
    let motion_ok: bool = win
        .add_event_listener_with_callback(
            WEB_EVENT_DEVICE_MOTION,
            on_motion.as_ref().unchecked_ref(),
        )
        .is_ok();
    on_motion.forget();
    let on_orient: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(|dispatched_event: JsValue| {
            web_handle_device_orientation(&dispatched_event);
        }) as Box<dyn FnMut(JsValue)>);
    let orient_ok: bool = win
        .add_event_listener_with_callback(
            WEB_EVENT_DEVICE_ORIENTATION,
            on_orient.as_ref().unchecked_ref(),
        )
        .is_ok();
    on_orient.forget();
    let attached: bool = motion_ok || orient_ok;
    if attached {
        WEB_DEVICE_MOTION_STATE.with(|cell: &RefCell<WebDeviceMotionState>| {
            if let Ok(mut active_style) = cell.try_borrow_mut() {
                active_style.set_listeners_attached(true);
            }
        });
    }
    attached
}

/// Drains the most recent browser-fused `DeviceMotionSample`, if a fresh sensor reading arrived since the previous poll.
///
/// # Returns
///
/// - `Option<DeviceMotionSample>` - Latest screen-aligned sample ready for `SystemEvent::DeviceMotion`.
#[must_use]
pub(crate) fn web_take_pending_device_motion() -> Option<DeviceMotionSample> {
    WEB_DEVICE_MOTION_STATE.with(|cell: &RefCell<WebDeviceMotionState>| {
        cell.try_borrow_mut()
            .ok()
            .and_then(|mut node_style: RefMut<'_, WebDeviceMotionState>| {
                if node_style.get_has_pending_sample() {
                    node_style.set_has_pending_sample(false);
                    Some(node_style.get_pending_sample())
                } else {
                    None
                }
            })
    })
}

/// Invokes a static Safari sensor `requestPermission()` method on `ctor_name`, attaching motion listeners if permission resolves as `"granted"`.
///
/// # Arguments
///
/// - `&Window` - Active browser `Window`.
/// - `&str` - Constructor name (`DeviceMotionEvent` or `DeviceOrientationEvent`).
///
/// # Returns
///
/// - `bool` - `true` when the browser exposed and invoked `requestPermission()`.
fn web_try_request_ctor_permission(win: &Window, ctor_name: &str) -> bool {
    let Ok(ctor_val) = Reflect::get(win.as_ref(), &JsValue::from_str(ctor_name)) else {
        return false;
    };
    if ctor_val.is_null() || ctor_val.is_undefined() {
        return false;
    }
    let Ok(req_val) = Reflect::get(&ctor_val, &JsValue::from_str(WEB_METHOD_REQUEST_PERMISSION))
    else {
        return false;
    };
    let Ok(req_fn) = req_val.dyn_into::<Function>() else {
        return false;
    };
    if let Ok(ret) = req_fn.call0(&ctor_val)
        && let Ok(promise) = ret.dyn_into::<Promise>()
    {
        let on_granted: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|res: JsValue| {
            if res.as_string().as_deref() == Some(WEB_PERMISSION_GRANTED) {
                let _: bool = web_attach_device_motion_listeners();
            }
        })
            as Box<dyn FnMut(JsValue)>);
        let chained: Promise = promise.then(&on_granted);
        on_granted.forget();
        WEB_PROMISE_NOOP_REJECT.with(|callback_fn: &Closure<dyn FnMut(JsValue)>| {
            let _: Promise = chained.catch(callback_fn);
        });
        return true;
    }
    false
}

/// Requests browser device motion/orientation permission (required on iOS 13+ Safari inside a user gesture) and attaches sensor listeners.
///
/// # Returns
///
/// - `bool` - `true` when permission request was dispatched or listeners were immediately attached.
pub(crate) fn web_request_motion_permission_impl() -> bool {
    let Some(win) = window() else {
        return false;
    };
    let motion_req: bool = web_try_request_ctor_permission(&win, WEB_CTOR_DEVICE_MOTION_EVENT);
    let orient_req: bool = web_try_request_ctor_permission(&win, WEB_CTOR_DEVICE_ORIENTATION_EVENT);
    if motion_req || orient_req {
        return true;
    }
    web_attach_device_motion_listeners()
}

/// Rasterizes a loaded DOM `<img>` element onto an offscreen 2D canvas and extracts its RGBA8 pixel buffer, upscaling vector SVGs to the active HiDPI `devicePixelRatio` for crisp Retina rendering.
///
/// # Arguments
///
/// - `&Document` - Active browser `Document`.
/// - `&Element` - Loaded `<img>` DOM element.
/// - `&str` - Source URL or data URI used to identify vector SVG assets.
///
/// # Returns
///
/// - `Option<ImageBuffer>` - Decoded RGBA8 `ImageBuffer`, or `None` if decoding or canvas readback fails.
fn web_rasterize_loaded_img(doc: &Document, img: &Element, url: &str) -> Option<ImageBuffer> {
    let raw_w: u32 = Reflect::get(img.as_ref(), &JsValue::from_str(WEB_PROP_NATURAL_WIDTH))
        .ok()
        .and_then(|item_val: JsValue| item_val.as_f64())
        .map(|item_count: f64| item_count.round().max(0.0) as u32)
        .unwrap_or(0);
    let raw_h: u32 = Reflect::get(img.as_ref(), &JsValue::from_str(WEB_PROP_NATURAL_HEIGHT))
        .ok()
        .and_then(|tex_v: JsValue| tex_v.as_f64())
        .map(|node_entry: f64| node_entry.round().max(0.0) as u32)
        .unwrap_or(0);
    let lower_url: String = url.to_ascii_lowercase();
    let is_svg_url: bool =
        lower_url.contains(WEB_EXT_SVG) || lower_url.starts_with(WEB_DATA_SVG_PREFIX);
    let missing_intrinsic: bool = raw_w == 0 || raw_h == 0;
    let is_vector_svg: bool = is_svg_url || missing_intrinsic;
    let (base_w, base_h): (u32, u32) = if !missing_intrinsic {
        (raw_w, raw_h)
    } else {
        (WEB_SVG_FALLBACK_WIDTH, WEB_SVG_FALLBACK_HEIGHT)
    };
    let (src_w, src_h): (u32, u32) = if is_vector_svg {
        let svg_scale: f64 = f64::from(web_device_pixel_ratio().clamp(1.0, WEB_SVG_RASTER_MAX_DPR));
        (
            (f64::from(base_w) * svg_scale).round().max(1.0) as u32,
            (f64::from(base_h) * svg_scale).round().max(1.0) as u32,
        )
    } else {
        (base_w, base_h)
    };
    let max_side: u32 = src_w.max(src_h);
    let (out_w, out_h): (u32, u32) = if max_side > WEB_IMAGE_MAX_DIM {
        let scale: f64 = f64::from(WEB_IMAGE_MAX_DIM) / f64::from(max_side);
        (
            (f64::from(src_w) * scale).round().max(1.0) as u32,
            (f64::from(src_h) * scale).round().max(1.0) as u32,
        )
    } else {
        (src_w, src_h)
    };
    let canvas_el: Element = doc.create_element(WEB_CANVAS_TAG).ok()?;
    let canvas: HtmlCanvasElement = canvas_el.dyn_into::<HtmlCanvasElement>().ok()?;
    canvas.set_width(out_w);
    canvas.set_height(out_h);
    let ctx_obj: Object = canvas.get_context(WEB_CONTEXT_2D).ok()??;
    let ctx2d: CanvasRenderingContext2d = ctx_obj.dyn_into::<CanvasRenderingContext2d>().ok()?;
    let _: Result<bool, JsValue> = Reflect::set(
        ctx2d.as_ref(),
        &JsValue::from_str(WEB_PROP_IMAGE_SMOOTHING_QUALITY),
        &JsValue::from_str(WEB_IMG_SMOOTHING_HIGH),
    );
    ctx2d.clear_rect(0.0, 0.0, f64::from(out_w), f64::from(out_h));
    let draw_val: JsValue =
        Reflect::get(ctx2d.as_ref(), &JsValue::from_str(WEB_METHOD_DRAW_IMAGE)).ok()?;
    let draw_fn: Function = draw_val.dyn_into::<Function>().ok()?;
    let args: Array = Array::of5(
        img.as_ref(),
        &JsValue::from_f64(0.0),
        &JsValue::from_f64(0.0),
        &JsValue::from_f64(f64::from(out_w)),
        &JsValue::from_f64(f64::from(out_h)),
    );
    let _: JsValue = draw_fn.apply(ctx2d.as_ref(), &args).ok()?;
    let img_data: ImageData = ctx2d
        .get_image_data(0.0, 0.0, f64::from(out_w), f64::from(out_h))
        .ok()?;
    let pixels: Vec<u8> = img_data.data().0;
    Some(ImageBuffer::new(out_w, out_h, pixels))
}

/// Asynchronously fetches and decodes `url` via a browser-native `<img>` element, finalizing waiters in `complete_network_image_load`.
///
/// # Arguments
///
/// - `&str` - Resolved image URL (local relative path or remote HTTP(S) URL).
pub(crate) fn web_load_network_image(url: &str) {
    let Some(doc) = window().and_then(|width_val: Window| width_val.document()) else {
        complete_network_image_load(url, None);
        return;
    };
    let Ok(img) = doc.create_element(WEB_TAG_IMG) else {
        complete_network_image_load(url, None);
        return;
    };
    let lower: String = url.to_ascii_lowercase();
    if lower.starts_with(WEB_SCHEME_HTTP) || lower.starts_with(WEB_SCHEME_HTTPS) {
        let _: Result<bool, JsValue> = Reflect::set(
            img.as_ref(),
            &JsValue::from_str(WEB_PROP_CROSS_ORIGIN),
            &JsValue::from_str(WEB_CORS_ANONYMOUS),
        );
    }
    let url_load: String = url.to_string();
    let img_load: Element = img.clone();
    let doc_load: Document = doc.clone();
    let on_load: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        let decoded: Option<ImageBuffer> =
            web_rasterize_loaded_img(&doc_load, &img_load, &url_load);
        complete_network_image_load(&url_load, decoded);
    }) as Box<dyn FnMut(JsValue)>);
    let url_err: String = url.to_string();
    let on_err: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(move |_: JsValue| {
        complete_network_image_load(&url_err, None);
    }) as Box<dyn FnMut(JsValue)>);
    drop(img.add_event_listener_with_callback(WEB_EVENT_LOAD, on_load.as_ref().unchecked_ref()));
    drop(img.add_event_listener_with_callback(WEB_EVENT_ERROR, on_err.as_ref().unchecked_ref()));
    on_load.forget();
    on_err.forget();
    let _: Result<bool, JsValue> = Reflect::set(
        img.as_ref(),
        &JsValue::from_str(WEB_PROP_SRC),
        &JsValue::from_str(url),
    );
}
