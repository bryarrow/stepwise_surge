use std::f64::consts::PI;

pub struct PenstockParams {
    length: f64, // L，压力引水道长度
    area: f64, // f，压力引水道断面面积
    roughness: f64, // n，压力引水道粗糙系数
    hydraulic_radius: f64, // R，压力引水道水力半径
}

impl PenstockParams {
    pub fn new(
               length: f64,
               area: f64,
               roughness: f64, 
    ) -> Self {
        PenstockParams {
            length,
            area,
            roughness,
            hydraulic_radius: (area/PI).sqrt() * 0.5,
        }
    }

    pub fn get_head_loss(&self, flow_speed: f64) -> f64 {
        // 计算水头损失
        (self.roughness.powf(2.0) * flow_speed.powf(2.0) * self.length)/
        (self.hydraulic_radius.powf(4.0/3.0))
    }
}

pub struct SurgeChamberParams{
    area: f64, // F，调压室面积
}

impl SurgeChamberParams {
    pub fn new(area: f64) -> Self {
        SurgeChamberParams { area }
    }
}

pub struct CalcParams {
    penstock_params: PenstockParams,
    surge_chamber_params: SurgeChamberParams,
    param_a: f64, // A
    param_alpha: f64, // α
    param_beta: f64, // β
}

impl CalcParams {
    pub fn new(g: f64,
               surge_area: f64,
               penstock_length: f64,
               penstock_area: f64,
               penstock_roughness: f64,
               unit_required_flow: f64,  // Q，机组所需流量
    ) -> Self {
        let period = 2.0*PI*((penstock_length*surge_area)/(penstock_area*g)).sqrt();
        CalcParams{
            penstock_params: PenstockParams::new(penstock_length, penstock_area, penstock_roughness),
            surge_chamber_params: SurgeChamberParams::new(surge_area),
            param_a: (unit_required_flow/surge_area) * (period/25.0),
            param_alpha: (penstock_area/surge_area) * (period/25.0),
            param_beta: (g/penstock_length) * (period/25.0),
        }
    }
}

pub struct State {
    water_level: f64, // Z，调压室水位
    penstock_speed: f64, // V，引水道流速
}

impl State {
    pub fn new(water_level: f64, penstock_speed: f64) -> Self {
        State {
            water_level,
            penstock_speed,
        }
    }

    pub fn from_v(init_speed: f64, params: &CalcParams) -> Self {
        let first_delta_z = params.param_a - params.param_alpha * init_speed; // ΔZ
        let first_water_level = 
            first_delta_z + params.penstock_params.get_head_loss(init_speed);  // Z1
        let init_head_loss = params.penstock_params.get_head_loss(init_speed);
        let first_delta_v = 
            params.param_beta * (first_water_level - init_head_loss); // ΔV
        let first_penstock_speed = init_speed - first_delta_v; // V1
        State {
            water_level: first_water_level,
            penstock_speed: first_penstock_speed,
        }
    }

    fn step(&self, params: &CalcParams) -> State {
        let delta_z = params.param_a - params.param_alpha * self.penstock_speed; // ΔZ
        let new_water_level = self.water_level - delta_z; // Zn
        let head_loss = params.penstock_params.get_head_loss(self.penstock_speed);
        let delta_v = params.param_beta * (new_water_level - head_loss); // ΔV
        let new_penstock_speed = self.penstock_speed - delta_v; // Vn
        State {
            water_level: new_water_level,
            penstock_speed: new_penstock_speed,
        }
    }
}

pub fn calculate_water_level_time_series(
    params: &CalcParams,
    initial_state: State,
    time_steps: usize,
) -> Vec<(f64, f64)> {
    let mut state = initial_state;
    let mut time_series = Vec::with_capacity(time_steps);

    for step in 0..time_steps {
        let time = step as f64;
        time_series.push((time, state.water_level));
        state = state.step(params);
    }

    time_series
}

