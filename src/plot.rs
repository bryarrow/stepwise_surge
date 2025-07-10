use std::ops::Range;

pub fn find_axis_range(
    data: &[(f64, f64)],
    padding_ratio: f64,
) -> Option<(Range<f64>, Range<f64>)> {
    if data.is_empty() {
        return None;
    }

    let (xs, ys): (Vec<_>, Vec<_>) = data.iter().cloned().unzip();

    let (x_min, x_max) = (
        xs.iter().copied().reduce(f64::min)?,
        xs.iter().copied().reduce(f64::max)?,
    );
    let (y_min, y_max) = (
        ys.iter().copied().reduce(f64::min)?,
        ys.iter().copied().reduce(f64::max)?,
    );

    let x_pad = (x_max - x_min) * padding_ratio;
    let y_pad = (y_max - y_min) * padding_ratio;

    Some( //
          ((x_min - x_pad)..(x_max + x_pad),
           y_min - y_pad..y_max + y_pad)
    )
}

pub fn plot_water_level_time_series(
    level_time_series: &[(f64, f64)], // 水位-时间序列
    output_file: &str,                // 输出文件名
) -> Result<(), Box<dyn std::error::Error>> {
    // 使用 Plotters 库绘制水位波动图
    use plotters::prelude::*;

    // 设置输出位置，绘图区域大小、颜色
    let root = BitMapBackend::new(output_file, (640, 480)).into_drawing_area();
    root.fill(&WHITE)?;

    // 设置坐标轴和图表标题
    let (x_spec, y_spec) = find_axis_range(level_time_series,0.05).unwrap();
    
    let mut chart = ChartBuilder::on(&root)
        .caption("调压室水位波动图", ("宋体", 25).into_font())
        .margin(5)
        .x_label_area_size(50)
        .y_label_area_size(50)
        .build_cartesian_2d(x_spec, y_spec)?;
    chart.configure_mesh()
        .x_desc("时间/s")
        .y_desc("水位/m")
        .axis_desc_style(("仿宋", 20).into_font())
        .label_style(("Arial", 14))
        .draw()?;

    // 绘制曲线
    chart
        .draw_series(LineSeries::new(
            level_time_series.iter().copied(),
            &BLUE,
        ))?;

    root.present()?;

    Ok(())
}