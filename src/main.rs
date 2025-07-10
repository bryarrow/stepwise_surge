mod calculation;
mod plot;

fn main() {
    // 调压室参数
    let params = calculation::CalcParams::new(
        9.81, // 重力加速度
        840.03, // 调压室面积
        495.74, // 引水道长度
        13.29, // 引水道面积
        0.012, // 引水道糙率
        0.0, // 机组所需流量
    );
    // 初始状态
    let init_state = calculation::State::from_v(4.0, &params);
    // 计算水位时间序列
    let level_time_series = calculation::calculate_water_level_time_series(&params, init_state, 1000);
    // 绘制水位波动图
    if let Err(e) = plot::plot_water_level_time_series(&level_time_series, "img_output/water_level_plot.png") {
        eprintln!("Error plotting water level time series: {}", e);
    }
}