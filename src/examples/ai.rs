use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha12Rng;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::{Duration, Instant};

// =====================
// Novelty search core
// =====================

fn gen_population(
    agents: usize,
    dimensions: usize,
    random_min: f64,
    random_max: f64,
    rng: &mut ChaCha12Rng,
) -> Vec<Vec<f64>> {
    let mut population: Vec<Vec<f64>> = Vec::with_capacity(agents);

    for _ in 0..agents {
        let mut agent: Vec<f64> = Vec::with_capacity(dimensions);
        for _ in 0..dimensions {
            let point = rng.random_range(random_min..=random_max);
            agent.push(point);
        }
        population.push(agent);
    }

    population
}

fn calc_novelty_score(
    target_agent: &[f64],
    target_agent_index: usize,
    population: &[Vec<f64>],
    archive: &[Vec<f64>],
    k: usize,
) -> f64 {
    let mut distances_vec: Vec<f64> = Vec::new();

    for a in archive {
        distances_vec.push(distances::vectors::euclidean(target_agent, a));
    }

    for (i, a) in population.iter().enumerate() {
        if i == target_agent_index {
            continue;
        }
        distances_vec.push(distances::vectors::euclidean(target_agent, a));
    }

    distances_vec.sort_by(|a, b| a.partial_cmp(b).unwrap());

    if distances_vec.is_empty() {
        return 0.0;
    }
    let kk = k.min(distances_vec.len());
    let sum = distances_vec[..kk].iter().sum::<f64>();
    sum / kk as f64
}

fn evaluate_novelty(
    population: &[Vec<f64>],
    archive: &mut Vec<Vec<f64>>,
    k: usize,
    threshold: f64,
) -> Vec<(Vec<f64>, f64)> {
    let mut scored: Vec<(Vec<f64>, f64)> = Vec::with_capacity(population.len());

    for (idx, agent) in population.iter().enumerate() {
        let novelty = calc_novelty_score(agent, idx, population, archive, k);
        if novelty > threshold {
            archive.push(agent.clone());
        }
        scored.push((agent.clone(), novelty));
    }

    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    scored
}

fn select_novelty(scored_population: &[(Vec<f64>, f64)], alive_agents: usize) -> Vec<Vec<f64>> {
    scored_population
        .iter()
        .take(alive_agents)
        .map(|(agent, _)| agent.clone())
        .collect()
}

fn replenish_novelty(
    selected_population: &[Vec<f64>],
    alive_agents: usize,
    killed_agents: usize,
    noise_min: f64,
    noise_max: f64,
    rng: &mut ChaCha12Rng,
) -> Vec<Vec<f64>> {
    let mut next_population: Vec<Vec<f64>> = Vec::with_capacity(killed_agents);

    for _ in 0..killed_agents {
        let p1 = &selected_population[rng.random_range(0..alive_agents)];
        let p2 = &selected_population[rng.random_range(0..alive_agents)];

        let mut child: Vec<f64> = Vec::with_capacity(p1.len());
        for i in 0..p1.len() {
            child.push((p1[i] + p2[i]) / 2.0);
        }

        for v in &mut child {
            *v += rng.random_range(noise_min..=noise_max);
        }

        next_population.push(child);
    }

    next_population
}

// =====================
// Simulation state
// =====================

#[derive(Clone)]
struct Params {
    k: usize,
    threshold: f64,
    agents: usize,
    alive_agents: usize,
    dimensions: usize,
    random_min: f64,
    random_max: f64,
    noise_min: f64,
    noise_max: f64,
    init_seed: u64,
    // 「初期は固定、突然変異は毎回変える」ならここだけランダムにすればOK
    mut_seed: u64,
}

struct Sim {
    params: Params,
    generation: usize,
    population: Vec<Vec<f64>>,
    archive: Vec<Vec<f64>>,
    rng_init: ChaCha12Rng,
    rng_mut: ChaCha12Rng,
}

impl Sim {
    fn new(params: Params) -> Self {
        let mut rng_init = ChaCha12Rng::seed_from_u64(params.init_seed);
        let rng_mut = ChaCha12Rng::seed_from_u64(params.mut_seed);

        let population = gen_population(
            params.agents,
            params.dimensions,
            params.random_min,
            params.random_max,
            &mut rng_init,
        );

        Self {
            params,
            generation: 0,
            population,
            archive: Vec::new(),
            rng_init,
            rng_mut,
        }
    }

    fn reset(&mut self) {
        *self = Sim::new(self.params.clone());
    }

    fn step_generation(&mut self) {
        let p = &self.params;
        let killed_agents = p.agents - p.alive_agents;

        let scored = evaluate_novelty(&self.population, &mut self.archive, p.k, p.threshold);
        let selected = select_novelty(&scored, p.alive_agents);
        let next = replenish_novelty(
            &selected,
            p.alive_agents,
            killed_agents,
            p.noise_min,
            p.noise_max,
            &mut self.rng_mut,
        );

        self.population.clear();
        self.population.extend(selected);
        self.population.extend(next);

        self.generation += 1;
    }
}

// =====================
// SDL2 drawing helpers
// =====================

fn world_to_screen(x: f64, y: f64, w: u32, h: u32, pad: i32) -> (i32, i32) {
    // ここは「いい感じに画面内へ収める」ための簡易正規化
    // random_min..random_max を前提にして [pad, w-pad] に写像
    // ただし突然変異で範囲をはみ出すので、軽く clamp する

    let x = x.clamp(-1.0, 2.0);
    let y = y.clamp(-1.0, 2.0);

    let sx = pad as f64 + (x + 1.0) * ((w as f64 - (pad * 2) as f64) / 3.0);
    let sy = pad as f64 + (y + 1.0) * ((h as f64 - (pad * 2) as f64) / 3.0);

    (sx as i32, sy as i32)
}

fn main() -> Result<(), String> {
    // ---- params ----
    let params = Params {
        k: 7,
        threshold: 0.5,
        agents: 200,
        alive_agents: 100,
        dimensions: 2,
        random_min: 0.0,
        random_max: 1.0,
        noise_min: -0.03,
        noise_max: 0.03,
        init_seed: 42,
        mut_seed: 12345, // ここを毎回変えると突然変異だけ変わる
    };

    let mut sim = Sim::new(params);

    // ---- SDL2 init ----
    let sdl = sdl2::init()?;
    let video = sdl.video()?;

    let window_w: u32 = 900;
    let window_h: u32 = 900;

    let window = video
        .window("Novelty Search (2D) - SDL2", window_w, window_h)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window
        .into_canvas()
        .accelerated()
        .present_vsync()
        .build()
        .map_err(|e| e.to_string())?;

    let mut event_pump = sdl.event_pump()?;

    // ---- controls ----
    let mut paused = false;
    let mut step_once = false;
    let mut steps_per_second: f64 = 30.0; // ↑↓で変更
    let mut last_step = Instant::now();

    'running: loop {
        // events
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'running,
                Event::KeyDown {
                    keycode: Some(Keycode::Space),
                    ..
                } => paused = !paused,
                Event::KeyDown {
                    keycode: Some(Keycode::N),
                    ..
                } => step_once = true,
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    ..
                } => sim.reset(),
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => steps_per_second = (steps_per_second * 1.2).min(240.0),
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => steps_per_second = (steps_per_second / 1.2).max(1.0),
                _ => {}
            }
        }

        // simulation update
        let interval = Duration::from_secs_f64(1.0 / steps_per_second.max(1.0));
        if (!paused && last_step.elapsed() >= interval) || step_once {
            sim.step_generation();
            last_step = Instant::now();
            step_once = false;
        }

        // draw
        canvas.set_draw_color(Color::RGB(10, 10, 12));
        canvas.clear();

        // archive: red
        canvas.set_draw_color(Color::RGB(240, 80, 80));
        for a in &sim.archive {
            let (x, y) = world_to_screen(a[0], a[1], window_w, window_h, 30);
            let _ = canvas.draw_point((x, y));
        }

        // population: white
        canvas.set_draw_color(Color::RGB(230, 230, 235));
        for a in &sim.population {
            let (x, y) = world_to_screen(a[0], a[1], window_w, window_h, 30);
            let _ = canvas.draw_point((x, y));
        }

        // (テキスト描画はフォントが必要なので最小版では省略)
        // 代わりに stdout に状況を出したいならここで println でもOK。

        canvas.present();

        // CPUを少し休ませる
        std::thread::sleep(Duration::from_millis(1));
    }

    Ok(())
}
