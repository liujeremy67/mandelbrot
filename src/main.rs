use num::Complex;
use rayon::prelude::*;
use std::env;
use std::str::FromStr;

// GOOD INPUTS
// DIFFICULT: cargo run --release -- 180 60 -1.1,0.3 -0.9,0.1
// CIRCULAR:  cargo run --release -- 120 40 0.2,0.7 0.5,0.3
// SPIRAL:    cargo run --release -- 160 50 -0.8,0.2 -0.6,-0.05
// STANDARD:  cargo run --release -- 120 40 -2.0,1.0 1.0,-1.0

// parse "a,b" into (a, b)
fn parse_pair<T: FromStr>(s: &str, sep: char) -> Option<(T, T)> {
    let idx = s.find(sep)?;
    let (l, r) = (&s[..idx], &s[idx + 1 ..]);
    Some((l.parse().ok()?, r.parse().ok()?))
}

// parse "re,im" into a complex<f64>
fn parse_complex(s: &str) -> Option<Complex<f64>> {
    let (re, im) = parse_pair(s, ',')?;
    Some(Complex { re, im })
}

// turn a pixel coordinate (x,y) into the complex plane
fn pixel_to_point(
    bounds: (usize, usize),
    pixel: (usize, usize),
    ul: Complex<f64>,
    lr: Complex<f64>,
) -> Complex<f64> {
    let (w, h) = (lr.re - ul.re, ul.im - lr.im);

    Complex {
        re: ul.re + pixel.0 as f64 * w / bounds.0 as f64,
        im: ul.im - pixel.1 as f64 * h / bounds.1 as f64,
    }
}

// mandelbrot escape-time
fn escape(c: Complex<f64>, limit: u32) -> u32 {
    // start at z = 0
    let mut z = Complex { re: 0.0, im: 0.0 };

    // iterate until divergence or limit
    for i in 0..limit {
        z = z * z + c;
        if z.norm_sqr() > 4.0 {
            return i;
        }
    }
    limit
}

fn main() {
    // handle command-line inputs
    // EXPECT: width height upper_left lower_right
    let args: Vec<String> = env::args().collect();

    if args.len() != 5 {
        eprintln!("usage: {} width height upper_left lower_right", args[0]);
        eprintln!("example:");
        eprintln!("  {} 120 60 -2.0,1.0 1.0,-1.0", args[0]);
        return;
    }

    // parse width/height
    let w: usize = args[1].parse().unwrap();
    let h: usize = args[2].parse().unwrap();

    // parse corners of complex plane
    let ul = parse_complex(&args[3]).expect("invalid upper-left coord");
    let lr = parse_complex(&args[4]).expect("invalid lower-right coord");

    // use rayon to parallelize per-row computation
    // each row is independent; rayon work-stealing balances load automatically
    let rows: Vec<String> = (0..h) // define num rows
        .into_par_iter() // splits to parallel iterators. each chunk given to worker (turn into parallel tasks)
        .map(|y| { // y is each elem from iter (so row index here)
            let mut row = String::with_capacity(w);

            for x in 0..w {
                // compute complex coordinate for current pixel
                let p = pixel_to_point((w, h), (x, y), ul, lr);

                // escape-time gives a number 0..limit; convert into ascii
                let it = escape(p, 255);

                // simple ascii ramp based on escape iteration
                // (white space for interior, darker chars for fast divergence)
                let ch = match it {
                    0..=5 => '.',
                    6..=20 => ',',
                    21..=50 => '-',
                    51..=100 => '+',
                    101..=200 => '*',
                    201..=254 => '#',
                    _ => ' ',
                };

                row.push(ch);
            }
            row
        })
        .collect();

    // print result
    for r in rows {
        println!("{}", r);
    }
}
