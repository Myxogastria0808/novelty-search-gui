use rand::{Rng, SeedableRng};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::Duration;

/*
1. 初期集団の生成: ランダムに個体を生成し、初期集団を形成する。
    - ※空間の次元を n とする。
    - 各個体が持つべき情報
        - 空間座標（行動記述子）: n 次元ベクトル
        - 新規性スコア: 実数値（例: `f64`）
    - 空間（環境）が持つべき情報
        - アーカイブ: 過去に「新規」と判断された n 次元ベクトルの集合
*/
pub fn gen_population(
    agents: usize,
    dimensions: usize,
    random_min: f64,
    random_max: f64,
    rng_mut: &mut rand_chacha::ChaCha12Rng,
) -> Vec<Vec<f64>> {
    // 集団の初期化
    let mut population: Vec<Vec<f64>> = Vec::new();

    //* 各個体の生成 *//
    for _ in 0..agents {
        // agentの初期化
        let mut agent: Vec<f64> = Vec::new();

        // dimensionsの次元分のランダム座標を生成
        for _ in 0..dimensions {
            let point = rng_mut.random_range(random_min..=random_max); // random_min 〜 random_max のランダム座標
            agent.push(point);
        }
        population.push(agent);
    }

    population
}

/*
2. 評価関数の適用: 各個体 x に対して、
    - 現在の対象の個体の座標と、アーカイブおよび現在の集団の他の各個体の座標との距離を計算し、
    - その中から k 個の最近傍を取り、その平均距離を新規性スコアとする。
        - 距離の計算にはユークリッド距離などのメトリックを用いる。
        - このスコアが大きいほど（近くにある他の個体が少ないほど）、新規性が高いと判断される。

3. アーカイブの更新:
    - 新規性スコアがあらかじめ定めた閾値を超えた個体の座標を、アーカイブに追加する。
 */
fn calc_novelty_score(
    target_agent: &[f64],
    target_agent_index: usize,
    population: &[Vec<f64>],
    archive: &[Vec<f64>],
    k: usize,
) -> f64 {
    // ==== 現在の他の個体との距離を格納する集合 ====
    let mut distances: Vec<f64> = Vec::new();

    // 1. アーカイブとの距離
    // "アーカイブに保存されている全個体"の座標との距離を計算
    for archive_agent in archive {
        let d = distances::vectors::euclidean(target_agent, archive_agent);
        distances.push(d);
    }

    // 2. "現在の集団"の「他の個体」との距離
    // 全個体との距離を計算してリストに追加
    for (current_agent_index, current_agent) in population.iter().enumerate() {
        if target_agent_index == current_agent_index {
            // 自分自身はスキップ
            continue;
        } else {
            // 他の個体との距離を計算
            let d = distances::vectors::euclidean(target_agent, current_agent);
            distances.push(d);
        }
    }

    // 3. 現在評価中の個体との距離を小さい順にソート
    distances.sort_by(|a, b| a.partial_cmp(b).unwrap());

    // 4. 近い順に k 個を見て、その平均距離をスコアとする
    if distances.is_empty() {
        return 0.0;
    }
    let kk = k.min(distances.len());
    // ==== 他の現在評価中の個体に近い順に k 個を見たときのそれぞれの距離の合計を格納する変数 ====
    let kk_distance_sum = distances[0..kk].iter().sum::<f64>();

    // 新規性スコア（平均距離）
    kk_distance_sum / kk as f64
}

pub fn evaluate_novelty(
    population: &[Vec<f64>],
    archive: &mut Vec<Vec<f64>>,
    k: usize,
    threshold: f64,
) -> Vec<(Vec<f64>, f64)> {
    // ==== agentの点数順にソートした現世代のpopulation ====
    // (agent, novelty_score)
    let mut novelty_scores: Vec<(Vec<f64>, f64)> = Vec::new();

    for (agent_index, agent) in population.iter().enumerate() {
        // 新規性スコアの計算
        let novelty_score = calc_novelty_score(agent, agent_index, population, archive, k);

        // 5. 閾値を超えたらアーカイブに追加
        if novelty_score > threshold {
            archive.push(agent.clone());
        }

        // 6. 次世代個体群に (個体, 新規性スコア) の組を追加
        novelty_scores.push((agent.clone(), novelty_score));
    }

    // 新規性スコアの高い順にソート
    novelty_scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    // (agent, novelty_score) の組を返す
    novelty_scores
}

/*
4. 選択:
    - 新規性スコアに基づいて、次世代に進む個体を選択する。
 */
pub fn select_novelty(scored_population: &[(Vec<f64>, f64)], alive_agents: usize) -> Vec<Vec<f64>> {
    // alive_agents文だけ新規性スコアの高い個体を選択
    scored_population
        .iter()
        .take(alive_agents)
        .map(|(agent, _score)| agent.clone())
        .collect()
}

/*
5. 交叉と突然変異:
    - 選択された個体を用いて交叉と突然変異を行い、新しい個体を生成する。
*/
pub fn replenish_novelty(
    selected_population: &[Vec<f64>],
    alive_agents: usize,
    killed_agents: usize,
    noise_min: f64,
    noise_max: f64,
    rng: &mut rand_chacha::ChaCha12Rng,
) -> Vec<Vec<f64>> {
    // ==== 生成された次世代個体群 ====
    let mut next_population: Vec<Vec<f64>> = Vec::new();
    // ==== 子供の個体 ====
    let mut child_agent: Vec<f64>;

    // === 交叉と突然変異 === //
    for _ in 0..killed_agents {
        // 交叉: ランダムに2個体を選んで平均を取る
        let parent1 = &selected_population[rng.random_range(0..alive_agents)];
        let parent2 = &selected_population[rng.random_range(0..alive_agents)];

        child_agent = Vec::new();

        for i in 0..parent1.len() {
            let mixed_agent = (parent1[i] + parent2[i]) / 2.0;
            child_agent.push(mixed_agent);
        }

        // 突然変異: 各次元に小さなランダムノイズを加える
        for dimension in &mut child_agent {
            let noise = rng.random_range(noise_min..=noise_max); // noise_min 〜 noise_max のランダムノイズ
            *dimension += noise;
        }

        next_population.push(child_agent);
    }

    next_population
}

pub fn main() {
    // sdl2の初期化
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let window = video_subsystem
        .window("Novelty Evaluation", 1000, 1000)
        .position_centered()
        .build()
        .unwrap();
    let mut canvas = window.into_canvas().build().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();

    // novelty searchの初期化
    let mut _generation: usize = 0; // 世代数カウンタ
    // ==== パラメータ ====
    let k: usize = 7; // 近傍として見る個体数
    let threshold: f64 = 0.5; // アーカイブ追加の閾値
    let agents: usize = 50; // 集団の個体数
    let alive_agents = 7; // 次世代に残す個体数
    let killed_agents = agents - alive_agents; // 次世代に進まない個体数
    let dimensions: usize = 2; // 空間の次元数
    let mut rng_init = rand_chacha::ChaCha12Rng::seed_from_u64(1); // 初期生成用のランダム生成器
    let mut rng_mut = rand_chacha::ChaCha12Rng::seed_from_u64(100); // 突然変異用のランダム生成器
    let random_min: f64 = 0.0; // 初期生成時のランダム座標の最小値
    let random_max: f64 = 1.0; // 初期生成時のランダム座標の最大値
    let noise_min: f64 = -0.6; // 突然変異ノイズの最小値
    let noise_max: f64 = 0.6; // 突然変異ノイズの最大値
    // ==== アーカイブ（最初は空）====
    let mut archive: Vec<Vec<f64>> = Vec::new();
    // ==== agentの点数順にソートした現世代のpopulation ====
    // (agent, novelty_score)
    let mut scored_population: Vec<(Vec<f64>, f64)>;
    // ==== 選択された次世代個体群 (alive_agentsの個体) ====
    let mut selected_population: Vec<Vec<f64>>;
    let remain_agents = 7; // 次世代に残す個体数
    // ==== 生成された次世代個体群 (killed_agentsで消えた個体の補填分の新しい子の個体) ====
    let mut next_population: Vec<Vec<f64>>;

    // ==== novelty searchの制御処理 ====
    // println!("--- Novelty Evaluation ---");

    // ==== 初期集団（2次元空間上の12点）====
    let mut population: Vec<Vec<f64>> =
        gen_population(agents, dimensions, random_min, random_max, &mut rng_init);

    'running: loop {
        // 背景
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();

        // ==== novelty searchの各世代の制御処理 ====
        // println!("\nGeneration {}", _generation);
        // println!("Archive size: {}", archive.len());

        // === 各個体について新規性の評価 === //
        // scored_population: Vec<(agent, novelty_score)>
        scored_population = evaluate_novelty(&population, &mut archive, k, threshold);

        // === 選択 (エリート選択) === //
        // remain_agents分だけ新規性スコアの高い個体を選択
        selected_population = select_novelty(&scored_population, remain_agents);

        // === 交叉と突然変異 === //
        next_population = replenish_novelty(
            &selected_population,
            alive_agents,
            killed_agents,
            noise_min,
            noise_max,
            &mut rng_mut,
        );

        // 次世代個体群を更新
        population.clear();
        population.extend(selected_population);
        population.extend(next_population);

        _generation += 1;

        // ==== sdl2 の描画処理 ====
        // 各個体を画面に描画 (archiveの各点を赤色の小さな四角で表示)
        // x: 500, y: 500 を中心座標とする
        for point in &archive {
            let x = (point[0] * 10.0) as i32 + 500;
            let y = (point[1] * 10.0) as i32 + 500;
            let rect = Rect::new(x, y, 1, 1);
            canvas.set_draw_color(Color::RGB(255, 0, 0));
            canvas.fill_rect(rect).unwrap();
        }

        // 各個体を画面に描画 (populationの各点を緑色の小さな四角で表示)
        for agent in &population {
            let x = (agent[0] * 10.0) as i32 + 500;
            let y = (agent[1] * 10.0) as i32 + 500;
            let rect = Rect::new(x, y, 1, 1);
            canvas.set_draw_color(Color::RGB(0, 255, 0));
            canvas.fill_rect(rect).unwrap();
        }

        // ==== sdl2 の制御処理 ====
        // 画面に表示
        canvas.present();

        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    break 'running;
                }
                _ => {}
            }
        }
        canvas.present();

        // 10fpsごとにnovelty evaluationを実行
        std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 100));
    }
}
