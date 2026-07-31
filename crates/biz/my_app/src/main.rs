//! 业务入口:启动原生 Viewer 并把业务数据 log 进去。
//!
//! 运行:`cargo run -p my_app`

use rerun::external::glam;

fn main() -> anyhow::Result<()> {
    // `spawn()` 会在本机弹出一个原生 Viewer 进程,并把数据通过 gRPC 推给它。
    // 想改成写文件用 `.save("out.rrd")?`;想连已开的 Viewer 用 `.connect_grpc()?`。
    let rec = rerun::RecordingStreamBuilder::new("my_app").spawn()?;

    run_business(&rec)?;

    Ok(())
}

/// 你的业务逻辑写在这里。
///
/// 下面是一个示例:随时间推移,让一个点沿螺旋线运动,并画出轨迹。
/// 替换成你自己的数据源(传感器、仿真、算法输出等)即可。
fn run_business(rec: &rerun::RecordingStream) -> anyhow::Result<()> {
    let mut trail: Vec<glam::Vec3> = Vec::new();

    for step in 0..500 {
        // 推进时间轴:Viewer 里可以按 `sim_time` 时间轴回放/拖动。
        rec.set_duration_secs("sim_time", step as f64 * 0.02);

        let t = step as f32 * 0.05;
        let pos = glam::vec3(t.cos() * 3.0, t.sin() * 3.0, t * 0.1);
        trail.push(pos);

        // 当前点(红色)。
        rec.log(
            "world/point",
            &rerun::Points3D::new([pos])
                .with_colors([rerun::Color::from_rgb(255, 60, 60)])
                .with_radii([0.2]),
        )?;

        // 历史轨迹(青色折线)。
        rec.log(
            "world/trail",
            &rerun::LineStrips3D::new([trail.clone()])
                .with_colors([rerun::Color::from_rgb(60, 200, 255)]),
        )?;
    }

    Ok(())
}
