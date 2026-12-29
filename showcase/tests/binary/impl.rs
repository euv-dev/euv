use super::*;

impl Drop for ScratchCaptureDir {
    fn drop(&mut self) {
        let _: io::Result<()> = fs::remove_dir_all(&self.path);
    }
}

impl WindowController for ShowcaseSurface {
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        if let Some(error) = &self.command_fault {
            return Err(error.clone());
        }
        self.inner.apply_command(command)
    }
}

impl PlatformBackend for ShowcaseSurface {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Headless
    }

    fn capabilities(&self) -> PlatformCapabilities {
        self.inner.capabilities()
    }

    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        self.inner.create_window(config)
    }

    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.inner.window_state(id)
    }

    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        self.inner.raw_window_handle(id)
    }

    fn poll_events(&mut self) -> Vec<WindowEvent> {
        if self.attempts.get() == 1
            && let Some(frozen) = self.freeze_after_first_loss.take()
        {
            frozen.set(true);
            self.foreground_on_wait = true;
            self.inner
                .push_event(WindowEvent::System(SystemEvent::Background));
        }
        self.inner.poll_events()
    }

    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        if self.foreground_on_wait {
            self.foreground_on_wait = false;
            self.inner
                .push_event(WindowEvent::System(SystemEvent::Foreground));
        }
        self.inner.wait_for_events()
    }

    fn present_framebuffer(
        &mut self,
        id: WindowId,
        frame: &Framebuffer,
    ) -> Result<(), PlatformError> {
        let attempt: u32 = self.attempts.get() + 1;
        self.attempts.set(attempt);
        if let Some(address) = &self.bridge_probe {
            let connected: bool = TcpStream::connect(address).is_ok();
            if DevAutomationBridge::is_enabled() {
                assert!(connected, "automation bridge is not listening at {address}");
            } else {
                assert!(
                    !connected,
                    "disabled automation bridge is listening at {address}"
                );
            }
        }
        if attempt >= self.close_after {
            self.inner.push_event(WindowEvent::CloseRequested(id));
        } else {
            self.inner.push_event(WindowEvent::RedrawRequested(id));
        }
        if self.failures.contains(&attempt) {
            return Err(self.fault.clone());
        }
        self.inner.present_framebuffer(id, frame)
    }

    fn read_clipboard(&self) -> Option<String> {
        self.inner.read_clipboard()
    }

    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.inner.write_clipboard(text)
    }

    fn system_theme(&self) -> ThemeMode {
        self.inner.system_theme()
    }
}
