use super::*;

mod count_aligned_squares {
  use super::*;

  mod with_one_square {
    use super::*;

    mod at_the_corners {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          #...#
          .....
          .....
          .....
          #...#
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 1);
      }
    }

    mod towards_a_side {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          .#..#
          .....
          .....
          .#..#
          .....
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 1);
      }
    }

    mod towards_the_center {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          .....
          .....
          .##..
          .##..
          .....
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 1);
      }
    }

    mod between_other_trees {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          #.###
          .##.#
          ##.##
          .#.#.
          .##.#
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 1);
      }
    }
  }

  mod with_two_squares {
    use super::*;

    mod a_square_with_another {
      use super::*;

      #[test]
      fn returns_2() {
        let map = String::from(
          r#"
          #..#
          .##.
          .##.
          #..#
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 2);
      }
    }

    mod a_square_at_the_bottom {
      use super::*;

      #[test]
      fn returns_2() {
        let map = String::from(
          r#"
          #...#
          .....
          ..#.#
          .....
          #.#.#
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 2);
      }
    }

    mod two_squares_in_intersection {
      use super::*;

      #[test]
      fn returns_2() {
        let map = String::from(
          r#"
          #...#..
          .......
          ..#...#
          .......
          #...#..
          .......
          ..#...#
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 2);
      }
    }

    mod two_squares_between_other_trees {
      use super::*;

      #[test]
      fn returns_2() {
        let map = String::from(
          r#"
          .##..
          .##.#
          .....
          #.##.
          ..##.
          "#.trim()
        );

        assert_eq!(count_aligned_squares(map), 2);
      }
    }
  }

  mod with_five_squares {
    use super::*;

    #[test]
    fn returns_5() {
      let map = String::from(
        r#"
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
        "#.trim()
      );

      assert_eq!(count_aligned_squares(map), 5);
    }
  }

  mod with_thirty_squares {
    use super::*;

    #[test]
    fn returns_30() {
      let map = String::from(
        r#"
        #####
        #####
        #####
        #####
        #####
        "#.trim()
      );

      assert_eq!(count_aligned_squares(map), 30);
    }
  }
}

mod count_rotated_squares {
  use super::*;

  mod with_a_single_square {
    use super::*;

    mod with_a_single_ortogonal_square {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          #...#
          .....
          .....
          .....
          #...#
          "#.trim()
        );

        assert_eq!(count_rotated_squares(map), 1);
      }
    }

    mod with_a_single_slightly_rotated_square {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          .#...
          ....#
          .....
          #....
          ...#.
          "#.trim()
        );

        assert_eq!(count_rotated_squares(map), 1);
      }
    }

    mod with_a_single_very_rotated_square {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          ..#..
          .....
          #...#
          .....
          ..#..
          "#.trim()
        );

        assert_eq!(count_rotated_squares(map), 1);
      }
    }

    mod with_a_single_counter_clockwise_rotated_square {
      use super::*;

      #[test]
      fn returns_1() {
        let map = String::from(
          r#"
          ....#..
          .......
          #......
          .......
          ......#
          .......
          ..#....
          "#.trim()
        );

        assert_eq!(count_rotated_squares(map), 1);
      }
    }
  }

  mod with_five_squares {
    use super::*;

    mod with_random_trees {
      use super::*;

      #[test]
      fn returns_5() {
        let map = String::from(
          r#"
          #.###
          .##.#
          ##.##
          .#.#.
          .##.#
          "#.trim()
        );

        assert_eq!(count_rotated_squares(map), 5);
      }
    }
  }

  mod with_six_squares {
    use super::*;

    mod with_ortogonal_squares {
      use super::*;

      #[test]
      fn returns_6() {
        let map = String::from(
          r#"
          #..#..#
          .......
          .......
          #..#..#
          .......
          .......
          #..#..#
          "#.trim()
        );

        assert_eq!(count_rotated_squares(map), 6);
      }
    }

    mod with_rotated_squares {
      use super::*;

      #[test]
      fn returns_6() {
        let map = String::from(
          r#"
          ..#....
          ....#..
          .#....#
          ...#...
          #....#.
          ..#....
          ....#..
          "#.trim()
        );

        assert_eq!(count_rotated_squares(map), 6);
      }
    }
  }

  mod with_a_full_grid {
    use super::*;

    #[test]
    fn returns_196() {
      let map = String::from(
        r#"
        #######
        #######
        #######
        #######
        #######
        #######
        #######
        "#.trim()
      );

      assert_eq!(count_rotated_squares(map), 196);
    }
  }
}
