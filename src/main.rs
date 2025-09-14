use bevy::prelude::*;

use crate::game_over::restart_game;


#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
enum GameState {
    #[default]
    Playing,
    GameOver
}

#[derive(Resource, Default)]
pub struct Score(u32);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins) 
        .init_state::<GameState>()
        .insert_resource(Score::default())
        .insert_resource(ClearColor(Color::srgb(0.45, 0.36, 0.47)))
        .add_systems(OnEnter(GameState::Playing), game::setup)
        .add_systems(Update, game::play.run_if(in_state(GameState::Playing)))
        .add_systems(Update, game::update_score.run_if(in_state(GameState::Playing)))
        .add_systems(OnEnter(GameState::GameOver), game_over::setup)
        .add_systems(Update, restart_game.run_if(in_state(GameState::GameOver)))
        .run();
}


mod game {
    use bevy::prelude::*;
    use crate::{GameState, Score};
    use rand::Rng;

    const MARGIN: f32 = 5.0;
    const PLATFORM_THICKNESS: f32 = 20.0;
    const PLATFORM_WIDTH: f32 = 200.0;
    const BALL_RADIUS: f32 = 50.0;
    const BOUNCE_DAMPING: f32 = 1.0;
    const GRAVITY: f32 = -350.0;

    #[derive(Component)]
    pub struct Ball;

    #[derive(Component)]
    pub struct Platform;

    #[derive(Component)] 
    pub struct Velocity(Vec3);

    #[derive(Component)]
    pub struct ScoreText;

    pub fn setup(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
        windows: Query<&Window>,
        game_over_query: Query<Entity, With<crate::game_over::GameOverText>>,
        cam_query: Query<Entity, With<Camera>>,
        mut clear_color: ResMut<ClearColor>,
        mut score: ResMut<Score>,
        score_query: Query<Entity, With<crate::game::ScoreText>>,
    ) {

        for game_over in game_over_query {
            commands.entity(game_over).despawn();
        }
        if let Ok(score) = score_query.single() {
            commands.entity(score).despawn();
        }
        for cam in cam_query.iter() {
            commands.entity(cam).despawn();
        }

        clear_color.0 = Color::srgb(0.45, 0.36, 0.47);
        score.0 = 0;

        let window = windows.single().unwrap();
        let half_height = window.height() / 2.0;
        let half_width = window.width() / 2.0 - 10.0;

        let mut rng = rand::rng();

        let random_number = rng.random_range(-half_width..half_width );
    
        commands.spawn(Camera2d);
        commands.spawn((
            Platform,
            Mesh2d(meshes.add(Rectangle::new(PLATFORM_WIDTH, PLATFORM_THICKNESS))),
            MeshMaterial2d(materials.add(Color::srgb(0.29, 0.23, 0.30))),
            Transform::from_xyz(random_number, -half_height + MARGIN + PLATFORM_THICKNESS,0.0)
        ));

        commands.spawn((
            Ball,
            Velocity(Vec3::new(0.0, 0.0, 0.0)),
            Mesh2d(meshes.add(Circle::new(BALL_RADIUS))),
            MeshMaterial2d(materials.add(Color::srgb(0.96, 0.81, 0.80))),
            Transform::from_xyz(-BALL_RADIUS, half_height - BALL_RADIUS - MARGIN, 0.0),
        ));

        commands.spawn((
            ScoreText,
            Text::new("Score: 0"),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(MARGIN + 12.0),
                left: Val::Px(MARGIN + 12.0),
                ..default()
            }
        ));
    }

    pub fn play(
        windows: Query<&mut Window>,
        mut balls: Query<(&mut Velocity, &mut Transform), With<Ball>>,
        mut platforms: Query<&mut Transform, (With<Platform>, Without<Ball>)>,
        time: Res<Time>,
        mut next_state: ResMut<NextState<GameState>>,
        keyboard_input: Res<ButtonInput<KeyCode>>,
        mut score: ResMut<Score>,
    ) {
        let window = windows.single().unwrap();
        
        stay_in_bounds(window, &mut balls, &mut platforms);
        move_platform(&mut platforms, keyboard_input);
        
        for (mut velocity, mut transform) in &mut balls {
            
            velocity.0.y += GRAVITY * time.delta_secs(); // gravity
            
            
            let mut platform = platforms.single_mut().unwrap();
            // platform position 
            let platform_y = platform.translation.y + PLATFORM_THICKNESS + BALL_RADIUS;
            let platform_x = platform.translation.x;
            let platform_x_min = platform.translation.x - ((PLATFORM_WIDTH + BALL_RADIUS) / 2.0);
            let platform_x_max = platform.translation.x + ((PLATFORM_WIDTH + BALL_RADIUS) / 2.0);

            transform.translation += velocity.0 * time.delta_secs(); // distance = speed * time

            if transform.translation.y <= platform_y && (transform.translation.x >= platform_x_min && transform.translation.x <= platform_x_max) {
                transform.translation.y = platform_y;

                if velocity.0.y < 0.0 { // moving downwards
                    velocity.0.y = -velocity.0.y * BOUNCE_DAMPING; // bounce
                    velocity.0.x -= platform_x* BOUNCE_DAMPING;
                    score.0 += 1;
                }
            }

            if transform.translation.y <= -window.height()/2.0 {
                next_state.set(GameState::GameOver);
            }
        }
    }   
    
    fn move_platform(
        platform: &mut Query<&mut Transform, (With<Platform>, Without<Ball>)>,
        keyboard_input: Res<ButtonInput<KeyCode>>,
    ) {
        if let Ok(mut transform) = platform.single_mut() {
            if keyboard_input.pressed(KeyCode::ArrowLeft) {
                transform.translation.x -= 5.0;
            }

            if keyboard_input.pressed(KeyCode::ArrowRight) {
                transform.translation.x += 5.0;
            }
        }
    }

    fn stay_in_bounds(
        window: &Window,
        balls: &mut Query<(&mut Velocity, &mut Transform), With<Ball>>,
        platforms: &mut Query<&mut Transform, (With<Platform>, Without<Ball>)>,
    ) {
        // let window = windows.single().unwrap();
        let mut platform = platforms.single_mut().unwrap();
        let mut ball = balls.single_mut().unwrap();
        let half_height = window.height() / 2.0 - BALL_RADIUS;
        let half_width = window.width() / 2.0;
        let half_platform = PLATFORM_WIDTH / 2.0;

        platform.translation.x = platform.translation.x.clamp(-half_width + half_platform - MARGIN, half_width - half_platform - MARGIN);
    
        if ball.1.translation.x >= half_width || ball.1.translation.x <= -half_width {
            ball.0.0.x = -ball.0.0.x;
        }
    
        if ball.1.translation.y >= half_height {
            ball.0.0.y = -ball.0.0.y;
        }

    }

    pub fn update_score (
        score: Res<Score>,
        mut query: Query<&mut Text, With<ScoreText>>,
    ) {
        
        if score.is_changed() {
            let mut text = query.single_mut().unwrap();
            text.0 = format!("Score: {}", score.0);
        } 
    }
}

mod game_over {
    use bevy::prelude::*;

    use crate::GameState;

    #[derive(Component)]
    pub struct GameOverText;

    pub fn restart_game(
        keyboard_input: Res<ButtonInput<KeyCode>>,
        mut next_state: ResMut<NextState<GameState>>,
    ) {
        if keyboard_input.pressed(KeyCode::Space){
            next_state.set(GameState::Playing);
        }
    }

    pub fn setup(
        mut commands: Commands,
        windows: Query<&Window>,
        mut clear_color: ResMut<ClearColor>,
        ball_query: Query<Entity, With<crate::game::Ball>>,
        platform_query: Query<Entity, With<crate::game::Platform>>,
        // score_query: Query<Entity, With<crate::game::ScoreText>>,
    ) {
        let window = windows.single().unwrap();

        if let Ok(ball) = ball_query.single() {
            commands.entity(ball).despawn();
        }
        if let Ok(platform) = platform_query.single() {
            commands.entity(platform).despawn();
        }
        // if let Ok(score) = score_query.single() {
        //     commands.entity(score).despawn();
        // }
        
        commands.spawn((
            GameOverText,
            Node {
                position_type: PositionType::Absolute,
                justify_self: JustifySelf::Center,
                align_self: AlignSelf::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
        )).with_children(|parent| {
            parent.spawn((
                GameOverText,
                Text::new("Game Over."),
                TextFont {
                    font_size: 32.0,
                    ..default()
                })
            );
            parent.spawn((
                GameOverText,
                Text::new("Press space to play again."),
                TextFont {
                    font_size: 10.0,
                    ..default()
                }
            ));
        });

        clear_color.0 = Color::srgba(0.3, 0.1, 0.1,0.5);

    }
}