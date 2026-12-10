use super::*;

/// Construction helper for `ShowcasePage`.
impl ShowcasePage {
    /// Creates a typed `ShowcasePage` component bound to `route` with `PageRetention::Freeze` lifecycle semantics.
    ///
    /// # Arguments
    ///
    /// - `&'static str` - Normalized route path.
    /// - `ShowcaseState` - Shared showcase reactive state.
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured lazy page component.
    #[must_use]
    pub fn new(route: &'static str, state: ShowcaseState, tokens: ThemeTokens) -> Self {
        Self {
            route,
            state,
            tokens,
        }
    }

    /// Clears scene focus whenever an input node remained focused across a route switch onto an interactive game page.
    fn blur_active_input_for_game_route() {
        let ctx: Context = current_context();
        let should_blur: bool = ctx.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_focus()
                    .focused_node()
                    .and_then(|fid: NodeId| tree.get_node(fid))
                    .is_some_and(|focused_node: &SceneNode| {
                        matches!(focused_node.get_kind(), NodeKind::Input(_))
                    })
            },
            false,
        );
        if should_blur {
            let blur_cbs: Vec<(EventHandler, Event)> = ctx
                .get_scene()
                .with_write(|tree: &mut SceneTree| tree.update_focus(None), Vec::new());
            for (cb, ev) in blur_cbs.into_iter() {
                if let Ok(mut handler_fn) = cb.try_borrow_mut() {
                    handler_fn(&ev);
                }
            }
        }
    }
}

/// Lifecycle hooks (`PageRetention::Freeze` + game pause/resume) for [`ShowcasePage`].
impl Lifecycle for ShowcasePage {
    /// Declares `PageRetention::Freeze` so departed showcase routes suspend without losing reactive state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page component reference.
    ///
    /// # Returns
    ///
    /// - `PageRetention` - Freeze retention strategy.
    fn retention_policy(&self) -> PageRetention {
        PageRetention::Freeze
    }
    /// Records lazy page creation and activates embedded game engines only when their page is displayed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page component reference.
    /// - `NodeId` - Mounted page root node handle.
    fn on_mount(&self, _node: NodeId) {
        let route: &str = self.get_route();
        let node_style: &ShowcaseState = self.get_state();
        let _: bool = {
            if let Some(mut updated_value) = (node_style.get_lifecycle_mounts()).try_get_untracked()
            {
                {
                    let char_item: &mut u32 = &mut updated_value;
                    *char_item = char_item.saturating_add(1);
                }
                (node_style.get_lifecycle_mounts()).set(updated_value)
            } else {
                false
            }
        };
        let _: bool = node_style
            .get_lifecycle_last_event()
            .set_if_changed(format!("MOUNT {route} (PageRetention::Freeze)"));
        if !node_style.get_bg_frozen().get_untracked() {
            let is_game_route: bool = route == ROUTE_GAME
                || route == ROUTE_GAME_3D
                || route == ROUTE_WATER
                || route == ROUTE_BLENDER;
            if is_game_route {
                Self::blur_active_input_for_game_route();
            }
            if route == ROUTE_GAME {
                node_style.get_game_host().resume_clean();
            } else if route == ROUTE_GAME_3D {
                node_style.get_game3d_host().resume_clean();
            } else if route == ROUTE_WATER {
                node_style.get_water_host().resume_clean();
            } else if route == ROUTE_BLENDER {
                node_style.get_blender_host().resume_clean();
            }
        }
    }

    /// Ensures the active page's embedded game engine runs exclusively while visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page component reference.
    /// - `NodeId` - Mounted page root node handle.
    fn on_activate(&self, _node: NodeId) {
        let route: &str = self.get_route();
        let node_style: &ShowcaseState = self.get_state();
        if !node_style.get_bg_frozen().get_untracked() {
            let is_game_route: bool = route == ROUTE_GAME
                || route == ROUTE_GAME_3D
                || route == ROUTE_WATER
                || route == ROUTE_BLENDER;
            if is_game_route {
                Self::blur_active_input_for_game_route();
            }
            if route == ROUTE_GAME {
                node_style.get_game_host().resume_clean();
            } else if route == ROUTE_GAME_3D {
                node_style.get_game3d_host().resume_clean();
            } else if route == ROUTE_WATER {
                node_style.get_water_host().resume_clean();
            } else if route == ROUTE_BLENDER {
                node_style.get_blender_host().resume_clean();
            }
        }
    }

    /// Freezes the departed page's reactive effects and pauses embedded 2D/3D engines at zero CPU cost.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page component reference.
    /// - `NodeId` - Frozen page root node handle.
    fn on_freeze(&self, _node: NodeId) {
        let route: &str = self.get_route();
        let node_style: &ShowcaseState = self.get_state();
        let _: bool = {
            if let Some(mut updated_value) =
                (node_style.get_lifecycle_freezes()).try_get_untracked()
            {
                {
                    let char_item: &mut u32 = &mut updated_value;
                    *char_item = char_item.saturating_add(1);
                }
                (node_style.get_lifecycle_freezes()).set(updated_value)
            } else {
                false
            }
        };
        let _: bool = node_style
            .get_lifecycle_last_event()
            .set_if_changed(format!("FREEZE {route} (effects & engines suspended)"));
        if route == ROUTE_GAME {
            node_style.get_game_host().freeze();
        } else if route == ROUTE_GAME_3D {
            node_style.get_game3d_host().freeze();
        } else if route == ROUTE_WATER {
            node_style.get_water_host().freeze();
        } else if route == ROUTE_BLENDER {
            node_style.get_blender_host().freeze();
        }
    }

    /// Resumes a previously frozen page and atomically flushes coalesced cross-page signal updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page component reference.
    /// - `NodeId` - Resumed page root node handle.
    fn on_resume(&self, _node: NodeId) {
        let route: &str = self.get_route();
        let node_style: &ShowcaseState = self.get_state();
        let _: bool = {
            if let Some(mut updated_value) =
                (node_style.get_lifecycle_resumes()).try_get_untracked()
            {
                {
                    let char_item: &mut u32 = &mut updated_value;
                    *char_item = char_item.saturating_add(1);
                }
                (node_style.get_lifecycle_resumes()).set(updated_value)
            } else {
                false
            }
        };
        let _: bool = node_style
            .get_lifecycle_last_event()
            .set_if_changed(format!("RESUME {route} (coalesced state synced)"));
        if !node_style.get_bg_frozen().get_untracked() {
            let is_game_route: bool = route == ROUTE_GAME
                || route == ROUTE_GAME_3D
                || route == ROUTE_WATER
                || route == ROUTE_BLENDER;
            if is_game_route {
                Self::blur_active_input_for_game_route();
            }
            if route == ROUTE_GAME {
                node_style.get_game_host().resume_clean();
            } else if route == ROUTE_GAME_3D {
                node_style.get_game3d_host().resume_clean();
            } else if route == ROUTE_WATER {
                node_style.get_water_host().resume_clean();
            } else if route == ROUTE_BLENDER {
                node_style.get_blender_host().resume_clean();
            }
        }
    }

    /// Records final disposal and ensures embedded game engines are paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page component reference.
    fn on_destroy(&self) {
        let route: &str = self.get_route();
        let node_style: &ShowcaseState = self.get_state();
        let _: bool = {
            if let Some(mut updated_value) =
                (node_style.get_lifecycle_destroys()).try_get_untracked()
            {
                {
                    let char_item: &mut u32 = &mut updated_value;
                    *char_item = char_item.saturating_add(1);
                }
                (node_style.get_lifecycle_destroys()).set(updated_value)
            } else {
                false
            }
        };
        if route == ROUTE_GAME {
            node_style.get_game_host().freeze();
        } else if route == ROUTE_GAME_3D {
            node_style.get_game3d_host().freeze();
        } else if route == ROUTE_WATER {
            node_style.get_water_host().freeze();
        } else if route == ROUTE_BLENDER {
            node_style.get_blender_host().freeze();
        }
    }
}

/// Component rendering implementation for [`ShowcasePage`].
impl ShowcasePage {
    /// Renders this showcase route lazily inside the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page component reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted page node handle.
    pub fn render(&self) -> NodeId {
        mount_route_by_name(self.get_route(), self.get_state(), self.get_tokens())
    }
}
