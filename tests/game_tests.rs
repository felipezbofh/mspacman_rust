use mspacman_rust::assets::{MASTER_PALETTE, PALETTES, SPRITES_16, TILES_8X8, WSG_WAVEFORMS};
use mspacman_rust::audio::{MsPacAudio, SAMPLES_PER_FRAME};
use mspacman_rust::controller::{detect_controller_kind, map_snapshot_with_kind, DetectedKind, GamepadSnapshot};
use mspacman_rust::game::{GameInputs, GameState, GhostMode, MsPacManGame, Tile};

#[test]
fn embedded_rom_assets_present() {
    assert_eq!(MASTER_PALETTE.len(), 16);
    assert_eq!(PALETTES.len(), 32);
    assert_eq!(TILES_8X8.len(), 256);
    assert_eq!(SPRITES_16.len(), 64);
    assert_eq!(WSG_WAVEFORMS.len(), 8);
    assert!(SPRITES_16[53].iter().any(|&p| p != 0)); // Ms. Pac-Man with red bow
    assert!(SPRITES_16[32].iter().any(|&p| p != 0)); // Ghost
    assert!(SPRITES_16[0].iter().any(|&p| p != 0));  // Cherry
}

#[test]
fn starts_in_free_play_attract_and_requires_start_press() {
    let mut game = MsPacManGame::new(true);
    assert!(game.free_play);
    assert_eq!(game.state, GameState::Attract);
    assert!(game.framebuffer.chunks_exact(4).any(|px| px[0] > 0 || px[1] > 0 || px[2] > 0));

    game.step_frame(GameInputs {
        start1: true,
        ..Default::default()
    });
    assert_eq!(game.state, GameState::Ready);

    for _ in 0..160 {
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.state, GameState::Playing);
}

#[test]
fn coin_op_mode_requires_credit_and_f3_toggles() {
    let mut game = MsPacManGame::new(true);
    assert!(!game.toggle_free_play());

    game.step_frame(GameInputs {
        start1: true,
        ..Default::default()
    });
    assert_eq!(game.state, GameState::Attract);

    game.step_frame(GameInputs {
        coin1: true,
        ..Default::default()
    });
    assert_eq!(game.credits, 1);

    game.step_frame(GameInputs {
        start1: true,
        ..Default::default()
    });
    assert_eq!(game.state, GameState::Ready);
    assert_eq!(game.credits, 0);
}

#[test]
fn moving_eats_dots_and_energizer_frightens_ghosts() {
    let mut game = MsPacManGame::new(true);
    game.step_frame(GameInputs { start1: true, ..Default::default() });
    for _ in 0..160 {
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.state, GameState::Playing);

    // Move left along row 23 eating dots
    for _ in 0..40 {
        game.step_frame(GameInputs { left: true, ..Default::default() });
    }
    assert!(game.active().score >= 30);
    assert!(game.active().dots_eaten >= 3);

    // Place Ms. Pac-Man directly on top-left energizer in ROM Maze 1 (col 1, row 2)
    game.ms_x = 1.5 * 8.0;
    game.ms_y = 2.5 * 8.0;
    game.step_frame(GameInputs::default());
    assert!(game.fright_timer > 0);
    assert_eq!(game.ghosts[0].mode, GhostMode::Frightened);
}

#[test]
fn ghosts_move_and_exit_ghost_house() {
    let mut game = MsPacManGame::new(true);
    game.step_frame(GameInputs { start1: true, ..Default::default() });
    for _ in 0..160 {
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.state, GameState::Playing);

    let blinky_start = (game.ghosts[0].x, game.ghosts[0].y);
    let pinky_start = (game.ghosts[1].x, game.ghosts[1].y);

    // Run 180 frames (3 seconds) of active gameplay
    for _ in 0..180 {
        game.step_frame(GameInputs::default());
    }

    let blinky_dist = (game.ghosts[0].x - blinky_start.0).hypot(game.ghosts[0].y - blinky_start.1);
    assert!(
        blinky_dist > 32.0,
        "Blinky should actively patrol the maze, moved only {:.1} px",
        blinky_dist
    );
    assert!(
        game.ghosts[1].y <= 11.5 * 8.0,
        "Pinky should exit the ghost house (start y={:.1}, current y={:.1})",
        pinky_start.1,
        game.ghosts[1].y
    );
    let pinky_dist = (game.ghosts[1].x - pinky_start.0).hypot(game.ghosts[1].y - pinky_start.1);
    assert!(
        pinky_dist > 24.0,
        "Pinky should move out into the maze after leaving the house, moved only {:.1} px",
        pinky_dist
    );
}

#[test]
fn all_four_rom_mazes_are_symmetric_and_fully_reachable() {
    use std::collections::{HashSet, VecDeque};

    let mut game = MsPacManGame::new(true);
    game.step_frame(GameInputs { start1: true, ..Default::default() });
    for _ in 0..160 {
        game.step_frame(GameInputs::default());
    }

    // Verify Maze 1 (already loaded at level 1), then advance to levels 3, 6, and 10
    let mut seen_mazes = HashSet::new();
    for level in [1u32, 3, 6, 10] {
        if level > 1 {
            // Trigger level load cleanly via clearing the last dot of level-1
            {
                let p = game.active_mut();
                p.level = level - 1;
                for t in &mut p.grid {
                    if matches!(*t, Tile::Dot | Tile::Energizer) {
                        *t = Tile::Empty;
                    }
                }
                p.dots_eaten = p.dots_total - 1;
                p.grid[23 * 28 + 13] = Tile::Dot;
            }
            game.ms_x = 13.5 * 8.0;
            game.ms_y = 23.5 * 8.0;
            game.state = GameState::Playing;
            game.step_frame(GameInputs::default());
            for _ in 0..120 {
                game.step_frame(GameInputs::default());
            }
        }

        let p = game.active();
        assert_eq!(p.level, level);
        seen_mazes.insert(p.maze_idx);

        // Verify horizontal symmetry of walls and BFS reachability of every dot/energizer
        let mut q = VecDeque::new();
        let mut vis = HashSet::new();
        q.push_back((13i32, 23i32));
        vis.insert((13i32, 23i32));
        while let Some((c, r)) = q.pop_front() {
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nc = (c + dc).rem_euclid(28);
                let nr = r + dr;
                if (0..31).contains(&nr) && !vis.contains(&(nc, nr)) {
                    let t = p.grid[nr as usize * 28 + nc as usize];
                    if !matches!(t, Tile::Wall | Tile::Gate) {
                        vis.insert((nc, nr));
                        q.push_back((nc, nr));
                    }
                }
            }
        }
        assert!(vis.contains(&(13, 11)), "Maze {} Blinky spawn unreachable", p.maze_idx);
        let mut energizers = 0;
        for r in 0..31 {
            for c in 0..28 {
                let t = p.grid[r * 28 + c];
                let mirror = p.grid[r * 28 + (27 - c)];
                assert_eq!(t == Tile::Wall, mirror == Tile::Wall, "Maze {} asymmetric at ({},{})", p.maze_idx, c, r);
                if matches!(t, Tile::Dot | Tile::Energizer) {
                    assert!(vis.contains(&(c as i32, r as i32)), "Maze {} unreachable dot at ({},{})", p.maze_idx, c, r);
                }
                if t == Tile::Energizer {
                    energizers += 1;
                }
            }
        }
        assert_eq!(energizers, 4, "Maze {} must have 4 energizers", p.maze_idx);
    }
    assert_eq!(seen_mazes.len(), 4);
}

#[test]
fn eating_frightened_ghost_awards_200_and_triggers_eyes() {
    let mut game = MsPacManGame::new(true);
    game.step_frame(GameInputs { start1: true, ..Default::default() });
    for _ in 0..160 {
        game.step_frame(GameInputs::default());
    }

    game.fright_timer = 200;
    game.ghosts[0].mode = GhostMode::Frightened;
    game.ghosts[0].x = game.ms_x;
    game.ghosts[0].y = game.ms_y;
    let before = game.active().score;
    game.step_frame(GameInputs::default());

    assert_eq!(game.ghosts[0].mode, GhostMode::Eaten);
    assert!(game.active().score >= before + 200);
    assert_eq!(game.state, GameState::EatPause);
}

#[test]
fn clearing_last_dot_advances_level_and_rotates_maze() {
    let mut game = MsPacManGame::new(true);
    game.step_frame(GameInputs { start1: true, ..Default::default() });
    for _ in 0..160 {
        game.step_frame(GameInputs::default());
    }

    // Leave just 1 dot directly on Ms. Pac-Man's tile
    {
        let p = game.active_mut();
        for t in &mut p.grid {
            if matches!(*t, Tile::Dot | Tile::Energizer) {
                *t = Tile::Empty;
            }
        }
        p.dots_eaten = p.dots_total - 1;
        p.grid[23 * 28 + 13] = Tile::Dot;
    }
    game.ms_x = 13.5 * 8.0;
    game.ms_y = 23.5 * 8.0;
    game.step_frame(GameInputs::default());
    assert_eq!(game.state, GameState::LevelFlash);

    for _ in 0..120 {
        game.step_frame(GameInputs::default());
    }
    assert_eq!(game.active().level, 2);
}

#[test]
fn audio_wsg_generates_735_samples_per_frame() {
    let mut audio = MsPacAudio::new();
    audio.play_start_jingle();
    let samples = audio.step_frame(true, false, false, 0.8);
    assert_eq!(samples.len(), SAMPLES_PER_FRAME);
    assert!(samples.iter().any(|&s| s.abs() > 0.02));
}

#[test]
fn gamepad_detection_and_mapping_support_ps5_xbox_generic() {
    assert_eq!(detect_controller_kind("DualSense Wireless Controller", "Gamepad", Some(0x054C)), DetectedKind::Ps5);
    assert_eq!(detect_controller_kind("Xbox Wireless Controller", "Gamepad", Some(0x045E)), DetectedKind::Xbox);
    assert_eq!(detect_controller_kind("USB Retro Pad", "HID", Some(0x1234)), DetectedKind::Generic);

    let snap = GamepadSnapshot {
        dpad_down: true,
        south: true,
        select: true,
        start: true,
        ..Default::default()
    };
    let mapped = map_snapshot_with_kind(&snap, DetectedKind::Ps5);
    assert!(mapped.down && mapped.action && mapped.coin && mapped.start1);
}
