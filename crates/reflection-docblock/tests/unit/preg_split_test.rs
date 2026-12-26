//! Upstream: phpdocumentor/reflection-docblock tests/unit/PregSplitTest.php

use php2rs_phpdocumentor_reflection_docblock::utils::{pattern, preg_split};

#[test]
fn testSimplePregSplit() {
    let result = preg_split(&pattern(r"/\s/"), "word split", -1, false).unwrap();
    assert_eq!(vec!["word", "split"], result);
}
