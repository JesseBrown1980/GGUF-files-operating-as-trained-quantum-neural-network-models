#![forbid(unsafe_code)]
#![deny(clippy::float_arithmetic)]
use gguf_qnn::virtual_qnn;
#[test]
fn exact_triangle_cost_and_qnn_control() {
    let p=[(0_i64,0_i64),(3,0),(0,4)];
    for [a,b,c] in [[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]] {
        let mut squared=[(a,b),(b,c),(c,a)].map(|(i,j)| {
            let dx=p[i].0-p[j].0;
            let dy=p[i].1-p[j].1;
            dx*dx+dy*dy
        });
        squared.sort_unstable();
        assert_eq!(squared,[9,16,25]);
        assert_eq!((3+4+5)/2,6);
        assert_eq!(3+4,7);
    }
    let margins=vec![vec![3,-2,1,-4],vec![-1,3,2,-2],vec![2,-1,-3,4]];
    let labels=[1,0,1,0];
    let weights=virtual_qnn::weights(3);
    let chosen=virtual_qnn::choose(&margins,&labels);
    let mut ranks=Vec::new();
    for (i,w) in weights.iter().enumerate() {
        let score=(0..labels.len()).filter(|&j| {
            let v=(0..3).map(|k|i128::from(w[k])*margins[k][j]).sum::<i128>();
            u8::from(v>0)==labels[j]
        }).count();
        let overhead=w.iter().map(|x|x.abs()).sum::<i64>();
        ranks.push((std::cmp::Reverse(score),overhead,i));
    }
    assert_eq!(ranks.len(),26);
    ranks.sort_unstable();
    let (n,_,i)=ranks[0];
    assert_eq!(chosen,(weights[i].clone(),n.0));
}
