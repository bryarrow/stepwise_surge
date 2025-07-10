use std::ops::Range;

fn find_axis_range(
    level_time_series: &[(f64, f64)], // 水位-时间序列
) -> (Range<f64>, Range<f64>) {
    let x_min;
    let x_max;
    let y_min;
    let y_max;
    
    if level_time_series.len() == 0{
        panic!("No level time series found");
    }
    
    if level_time_series.first().unwrap().0 < 0.0 {
        x_min = level_time_series.first().unwrap().0-0.5;
    }else{
        x_min = level_time_series.first().unwrap().0+0.5;
    }
    if level_time_series.last().unwrap().0 < 0.0 {
        x_max = level_time_series.last().unwrap().0 - 0.5;
    }else { 
        x_max = level_time_series.last().unwrap().0 + 0.5;
    }
    if level_time_series.first().unwrap().1 < 0.0{
        y_min = level_time_series.last().unwrap().1 - 0.5;
    }else { 
        y_min = level_time_series.last().unwrap().1 + 0.5;
    }
    if level_time_series.last().unwrap().1 < 0.0 {
        y_max = level_time_series.first().unwrap().1 + 0.5;
    }else {
        y_max = level_time_series.last().unwrap().1 + 0.5;
    }
    let x_spec = x_min..x_max;
    let y_spec = y_min..y_max;
    (x_spec, y_spec)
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
    let (x_spec, y_spec) = find_axis_range(level_time_series);
    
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