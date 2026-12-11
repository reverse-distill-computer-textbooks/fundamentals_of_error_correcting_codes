// Exact inference on a single even-parity factor with finite |LLR| <= 12.
fn check_extrinsic(llrs: &[f64]) -> Result<Vec<f64>, &'static str> {
    if !(2..=8).contains(&llrs.len()) || llrs.iter().any(|x| !x.is_finite() || x.abs() > 12.) {
        return Err("expected 2..8 finite LLRs in [-12, 12]");
    }
    let v: Vec<_> = llrs.iter().map(|x|(x/2.).tanh()).collect();
    Ok((0..v.len()).map(|i| 2. * v.iter().enumerate().filter_map(|(j,&x)| (j!=i).then_some(x))
        .product::<f64>().atanh()).collect())
}
fn main() {
    let channel = [2., -1., 0.3];
    let post: Vec<_> = channel.iter().zip(check_extrinsic(&channel).unwrap()).map(|(x,y)|x+y).collect();
    let decisions = |q: &[f64]| q.iter().map(|x|u8::from(*x < 0.)).collect::<Vec<_>>();
    println!("Hard decisions: {:?}", decisions(&channel));
    println!("Posterior decisions: {:?}", decisions(&post));
    println!("Posterior LLR: {}",post.iter().map(|x|format!("{x:.6}")).collect::<Vec<_>>().join(", "));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_exhaustive_marginals() {
        let values = [-4., -0.3, 0., 0.3, 4.];
        let mut cases = 0;
        for n in 2..=5 {
            for mut word in 0..5usize.pow(n as u32) {
                let obs: Vec<_> = (0..n).map(|_| {let x=values[word%5]; word/=5; x}).collect();
                let out = check_extrinsic(&obs).unwrap();
                for i in 0..n {
                    let mut mass = [0.;2];
                    for bits in 0..1u32<<n {
                        if bits.count_ones()%2!=0 {continue;}
                        let e = obs.iter().enumerate().filter(|(j,_)|bits>>j&1==0).map(|(_,x)|x).sum::<f64>();
                        mass[(bits>>i&1) as usize] += e.exp();
                    }
                    assert!(((mass[0]/mass[1]).ln() - obs[i]-out[i]).abs()<1e-10);
                }
                cases+=1;
            }
        }
        assert_eq!(cases,3900);
    }
    #[test]
    fn edges() {
        assert!(check_extrinsic(&[0.]).is_err());
        assert!(check_extrinsic(&[0.,f64::NAN]).is_err());
        assert!(check_extrinsic(&[12.;8]).unwrap().iter().all(|x| x.is_finite()));
    }
}
