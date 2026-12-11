use std::{fs, io, time::Instant, hint::black_box};

const DATA: [(f64, f64); 4] = [(-2.0,-4.0),(-1.0,-2.0),(1.0,2.0),(2.0,4.0)];
const PATH: &str = "milestone-001.bin";

struct Model { weight: f64 }
impl Model {
    fn predict(&self, x: f64) -> f64 { self.weight * x }
    fn loss(&self) -> f64 {
        DATA.iter().map(|&(x,y)| (self.predict(x)-y).powi(2)).sum::<f64>() / DATA.len() as f64
    }
    fn gradient(&self) -> f64 {
        DATA.iter().map(|&(x,y)| 2.0*x*(self.predict(x)-y)).sum::<f64>() / DATA.len() as f64
    }
    fn step(&mut self) { self.weight -= 0.1 * self.gradient(); }
    fn train(&mut self) { for _ in 0..100 { self.step(); } }
    fn save(&self, path: &str) -> io::Result<()> { fs::write(path, self.weight.to_le_bytes()) }
    fn load(path: &str) -> io::Result<Self> {
        let bytes: [u8;8] = fs::read(path)?.try_into().map_err(|_| io::Error::new(io::ErrorKind::InvalidData,"expected 8 bytes"))?;
        let weight = f64::from_le_bytes(bytes);
        if !weight.is_finite() { return Err(io::Error::new(io::ErrorKind::InvalidData,"nonfinite weight")); }
        Ok(Self { weight })
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("train") => {
            let mut model = Model { weight: 0.0 };
            println!("Initial loss: {}", model.loss());
            let start = Instant::now();
            model.train();
            println!("Training time: {:?}", start.elapsed());
            println!("Weight: {}; final loss: {}", model.weight, model.loss());
            model.save(PATH)?;
            println!("Saved {} bytes", fs::metadata(PATH)?.len());
        }
        Some("predict") => {
            let x: f64 = args.get(2).ok_or("provide an input number")?.parse()?;
            if !x.is_finite() { return Err("input must be finite".into()); }
            println!("{}", Model::load(PATH)?.predict(x));
        }
        Some("trace") => {
            let mut model = Model { weight: 0.0 };
            println!("step | old weight | gradient | new weight | loss");
            for i in 1..=10 {
                let old = model.weight;
                let gradient = model.gradient();
                model.step();
                println!("{i} | {old} | {gradient} | {} | {}", model.weight, model.loss());
            }
        }
        Some("benchmark") => {
            let model = Model::load(PATH)?;
            let start = Instant::now();
            for i in 0..1_000_000 { black_box(black_box(&model).predict(black_box(i as f64))); }
            println!("1 million predictions: {:?}", start.elapsed());
        }
        _ => return Err("usage: train | predict NUMBER | trace | benchmark".into()),
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn learns_and_generalizes() {
        let mut m = Model { weight: 0.0 };
        assert_eq!(std::mem::size_of::<Model>(), 8);
        assert_eq!(m.loss(), 10.0);
        m.train();
        assert!(m.loss() < 1e-12);
        for x in [-7.0, 0.0, 3.5, 100.0] { assert!((m.predict(x)-2.0*x).abs()<1e-9); }
    }
    #[test]
    fn first_gradient_step() {
        let mut m = Model { weight: 0.0 };
        assert_eq!(m.gradient(), -10.0);
        m.step();
        assert_eq!(m.weight, 1.0);
        assert_eq!(m.loss(), 2.5);
    }
    #[test]
    fn persistence() {
        let path = std::env::temp_dir().join(format!("ai-learning-001-{}.bin",std::process::id()));
        let path = path.to_str().unwrap();
        let mut m = Model { weight: 0.0 };
        m.train();
        m.save(path).unwrap();
        assert_eq!(fs::metadata(path).unwrap().len(),8);
        assert_eq!(Model::load(path).unwrap().weight,m.weight);
        fs::write(path,[0u8;7]).unwrap();
        assert!(Model::load(path).is_err());
        fs::remove_file(path).unwrap();
    }
}
