//! Switches that turn GPU passes off, to find on a device which one drops frames: the page's
//! `?gpu=` query on the web (`ISO_GPU` natively), such as `?gpu=nopost,scale50`.

use std::sync::OnceLock;

/// Which GPU passes run this session.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuFlags {
    /// Depth pass, depth of field, grade and lamp glow in the presentation pass.
    pub post: bool,
    /// The lit scene shader; off, sprites draw plain.
    pub light: bool,
    /// Light shafts over the scene.
    pub shafts: bool,
    /// Cloud shadows over the scene.
    pub clouds: bool,
    /// Share of the screen's pixels on each side the scene is drawn at (0.25–1).
    pub scale: f32,
    /// The fires' light in the scene shader.
    pub lamps: bool,
    /// The sprites' normal maps in the scene shader; off, sprites keep their drawn colour.
    pub normals: bool,
    /// The water's net, foam and wake; off, water is one flat colour.
    pub water: bool,
    /// The scene shader in `mediump` instead of `highp`.
    pub mediump: bool,
}

impl Default for GpuFlags {
    fn default() -> Self {
        Self {
            post: true,
            light: true,
            shafts: true,
            clouds: true,
            scale: 1.0,
            lamps: true,
            normals: true,
            water: true,
            mediump: false,
        }
    }
}

impl GpuFlags {
    /// The flags a query string asks for; anything unknown is ignored.
    pub fn parse(query: &str) -> Self {
        let mut flags = Self::default();
        let Some(list) = query
            .trim_start_matches('?')
            .split('&')
            .find_map(|pair| pair.strip_prefix("gpu="))
        else {
            return flags;
        };
        for flag in list.split([',', '+']) {
            match flag {
                "nopost" => flags.post = false,
                "nolight" => flags.light = false,
                "noshafts" => flags.shafts = false,
                "noclouds" => flags.clouds = false,
                "nolamps" => flags.lamps = false,
                "nonormals" => flags.normals = false,
                "nowater" => flags.water = false,
                "mediump" => flags.mediump = true,
                _ => {
                    if let Some(percent) = flag
                        .strip_prefix("scale")
                        .and_then(|p| p.parse::<f32>().ok())
                    {
                        flags.scale = (percent / 100.0).clamp(0.25, 1.0);
                    }
                }
            }
        }
        flags
    }

    /// `fragment` with the switches that change the scene shader itself: `#define`s after its
    /// `#version` line, and `mediump` in place of `highp`.
    pub fn scene_fragment(&self, fragment: &str) -> String {
        let mut defines = String::new();
        for (on, name) in [
            (self.lamps, "NO_LAMPS"),
            (self.normals, "NO_NORMALS"),
            (self.water, "NO_WATER"),
        ] {
            if !on {
                defines.push_str(&format!("#define {name}\n"));
            }
        }
        let (version, body) = fragment.split_once('\n').unwrap_or((fragment, ""));
        let body = if self.mediump {
            body.replace("precision highp float;", "precision mediump float;")
        } else {
            body.to_owned()
        };
        format!("{version}\n{defines}{body}")
    }

    /// The flags of this session, read once.
    pub fn current() -> Self {
        static FLAGS: OnceLock<GpuFlags> = OnceLock::new();
        *FLAGS.get_or_init(|| Self::parse(&query()))
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_route_query(output_ptr: *mut u8, output_capacity: usize) -> isize;
}

#[cfg(target_arch = "wasm32")]
fn query() -> String {
    const OUTPUT_CAPACITY: usize = 1024;
    let mut output = Vec::with_capacity(OUTPUT_CAPACITY);
    let length = unsafe { iso_route_query(output.as_mut_ptr(), OUTPUT_CAPACITY) };
    if length < 0 || length as usize > OUTPUT_CAPACITY {
        return String::new();
    }
    unsafe {
        output.set_len(length as usize);
    }
    String::from_utf8(output).unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
fn query() -> String {
    std::env::var("ISO_GPU")
        .map(|list| format!("gpu={list}"))
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "gpu_flags.test.rs"]
mod tests;
