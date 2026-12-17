//! The facet certificate of a small rung: header counts and one block per class.

use maph::search::certificate::certificate;

#[test]
fn the_certificate_of_the_smallest_rung_names_every_class() {
    let text = certificate(2, 2, 2, 2);
    assert!(text.contains("maph facet certificate (2,2,2,2)"), "{text}");
    assert!(text.contains("vertices 16"), "{text}");
    let classes: Vec<&str> = text.lines().filter(|l| l.starts_with("class ")).collect();
    assert_eq!(classes.len(), 2, "expected 2 classes at (2,2,2,2):\n{text}");
    assert!(text.contains("closed under adjacency: yes"), "{text}");
    for (i, line) in classes.iter().enumerate() {
        assert!(line.contains(" ridges "), "{line}");
        assert!(!line.contains("unlisted"), "{line}");
        assert!(
            line.starts_with(&format!("class {i}: inequality [")),
            "{line}"
        );
        assert!(line.contains(" tight ["), "{line}");
    }
}

/// The certificate of (2,3,2,4): its classes, inequalities, tight vertices and adjacency closure.
#[test]
#[ignore = "ridge double descriptions per class; run explicitly"]
fn the_certificate_of_the_second_rung_closes() {
    let text = certificate(2, 3, 2, 4);
    assert!(text.contains("facet classes 9"), "{text}");
    assert!(text.contains("closed under adjacency: yes"), "{text}");
    assert!(!text.contains("unlisted"), "{text}");
    std::fs::write("/tmp/certificate_2324.txt", &text).ok();
}
