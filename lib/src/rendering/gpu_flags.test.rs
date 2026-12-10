use super::*;

#[test]
fn no_query_keeps_every_pass() {
    assert_eq!(GpuFlags::parse(""), GpuFlags::default());
    assert_eq!(GpuFlags::parse("?fps=60"), GpuFlags::default());
}

#[test]
fn the_query_turns_passes_off_and_scales_the_scene() {
    let flags = GpuFlags::parse("?fps=60&gpu=nopost,noshafts,scale50");
    assert!(!flags.post);
    assert!(flags.light);
    assert!(!flags.shafts);
    assert!(flags.clouds);
    assert_eq!(flags.scale, 0.5);
}

#[test]
fn the_scale_stays_within_its_range() {
    assert_eq!(GpuFlags::parse("gpu=scale5").scale, 0.25);
    assert_eq!(GpuFlags::parse("gpu=scale300").scale, 1.0);
    assert!(!GpuFlags::parse("gpu=nolight+noclouds").light);
}

#[test]
fn shader_switches_become_defines_after_the_version_line() {
    let source = "#version 100\nprecision highp float;\nvoid main() {}";
    assert_eq!(GpuFlags::default().scene_fragment(source), source);
    let flags = GpuFlags::parse("gpu=nolamps,nowater,mediump");
    assert!(flags.normals);
    assert_eq!(
        flags.scene_fragment(source),
        "#version 100\n#define NO_LAMPS\n#define NO_WATER\nprecision mediump float;\nvoid main() {}"
    );
}
