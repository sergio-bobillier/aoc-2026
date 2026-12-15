use super::*;

mod instructions_for {
    use super::*;

    mod with_a_complete_barcode {
        use super::*;

        #[test]
        fn it_returns_the_expected_instructions() {
            assert_eq!(instructions_for("rgbrgbrgbr"), "rgb")
        }
    }

    mod with_a_barcode_with_a_missing_character {
        use super::*;

        #[test]
        fn it_returns_the_expected_instructions() {
            assert_eq!(instructions_for("?rv"), "vr")
        }

        #[test]
        fn it_returns_four_instructions() {
            assert_eq!(instructions_for("b?rr").len(), 4)
        }
    }

    mod with_a_barcode_with_missing_characters {
        use super::*;

        #[test]
        fn it_returns_four_instructions() {
            assert_eq!(instructions_for("??bg?v??").len(), 4)
        }

        #[test]
        fn it_returns_five_instructions() {
            assert_eq!(instructions_for("o??v???y").len(), 5)
        }
    }

    mod with_a_barcode_with_a_single_legible_character {
        use super::*;

        #[test]
        fn it_returns_the_expected_instructions() {
            assert_eq!(instructions_for("??b?????"), "b")
        }
    }

    mod with_a_barcode_with_no_legible_characters {
        use super::*;

        #[test]
        fn it_returns_the_expected_instructions() {
            assert_eq!(instructions_for("???"), "r")
        }
    }
}
