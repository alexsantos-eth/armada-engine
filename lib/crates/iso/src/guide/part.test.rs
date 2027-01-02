use super::*;

#[test]
fn a_guide_comes_back_as_it_was_saved() {
    for guide in [
        Guide::over(),
        Guide {
            step: Some(GuideStep::Gather),
            waited: 340,
            lessons: [crate::guide::Lesson::Walk].into_iter().collect(),
        },
    ] {
        let systems = with_guide(serde_json::json!({ "other": 1 }), &guide);
        assert_eq!(systems["other"], 1);
        assert_eq!(saved_guide(&systems), Some(guide));
    }
}

#[test]
fn a_save_from_before_the_lessons_has_learnt_none() {
    let old = serde_json::json!({ GUIDE_PART: { "version": 1, "step": "tool", "waited": 5 } });
    let guide = saved_guide(&old).unwrap();
    assert_eq!(guide.lessons, crate::guide::Lessons::none());
}

#[test]
fn a_save_without_it_or_of_another_version_has_none() {
    assert_eq!(saved_guide(&serde_json::json!({})), None);
    let mut systems = with_guide(serde_json::Value::Null, &Guide::landing());
    systems[GUIDE_PART]["version"] = 9.into();
    assert_eq!(saved_guide(&systems), None);
}
