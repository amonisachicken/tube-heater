// SPDX-License-Identifier: GPL-3.0-or-later

fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/tube-heater.ico");
        resource
            .compile()
            .expect("failed to embed the Windows icon resource");
    }
}
