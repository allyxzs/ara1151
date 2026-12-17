
pub const AREAS: [&str; 5] = ["mobility", "medication", "hydration", "falls", "social"];
pub const STEPS: [&str; 5] = [
    "Walk together for ten minutes after breakfast, on a flat, familiar route.",
    "Use a weekly pill organizer and check it together every Sunday.",
    "Keep a filled water bottle within reach and refill it at each meal.",
    "Remove loose rugs and add a night light on the way to the bathroom.",
    "Schedule one call or visit with family or a friend this week.",
];
#[derive(Debug, PartialEq)]
pub struct Assessment { pub score: u32, pub level: &'static str, pub weakest: &'static str, pub next_step: &'static str, pub areas: [u8; 5] }
pub fn assess(areas: [u8; 5]) -> Assessment {
    let total: u32 = areas.iter().map(|v| (*v).min(2) as u32).sum();
    let score = total * 10;
    let level = if score >= 80 { "well supported" } else if score >= 50 { "steady with gaps" } else { "needs closer support" };
    let mut wi = 0usize;
    for i in 1..5 { if areas[i] < areas[wi] { wi = i; } }
    Assessment { score, level, weakest: AREAS[wi], next_step: STEPS[wi], areas }
}
pub fn parse_areas(json: &str) -> [u8; 5] {
    let mut out = [0u8; 5];
    for (i, key) in AREAS.iter().enumerate() {
        if let Some(pos) = json.find(&format!("\"{}\"", key)) {
            let rest = &json[pos + key.len() + 2..];
            if let Some(c) = rest.chars().find(|c| c.is_ascii_digit()) {
                out[i] = c.to_digit(10).unwrap_or(0).min(2) as u8;
            }
        }
    }
    out
}
pub fn to_json(r: &Assessment) -> String {
    let items: Vec<String> = AREAS.iter().zip(r.areas.iter())
        .map(|(l, v)| format!("{{\"label\":\"{}\",\"value\":{}}}", l, v)).collect();
    format!("{{\"score\":{},\"level\":\"{}\",\"weakest\":\"{}\",\"next_step\":\"{}\",\"items\":[{}]}}",
        r.score, r.level, r.weakest, r.next_step, items.join(","))
}
pub fn demo() -> Assessment { assess([2, 1, 2, 0, 1]) }
pub fn grafico() -> String {
    let r = demo();
    let mut bars = String::new();
    for (i, (l, v)) in AREAS.iter().zip(r.areas.iter()).enumerate() {
        let h = (*v as u32) * 90; let x = 60 + i * 110;
        bars.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"64\" height=\"{}\" rx=\"10\" fill=\"#a78bfa\"/><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"#fff\" font-family=\"sans-serif\" font-size=\"16\">{}</text><text x=\"{}\" y=\"258\" text-anchor=\"middle\" fill=\"#c9d2e0\" font-family=\"sans-serif\" font-size=\"13\">{}</text>",
            x, 230 - h, h, x + 32, 222 - h, v, x + 32, l));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 640 290\"><rect width=\"640\" height=\"290\" rx=\"20\" fill=\"#150f24\"/><text x=\"32\" y=\"40\" fill=\"#fff\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"bold\">Senior Guide - demo areas (0-2)</text>{}</svg>\n", bars)
}
