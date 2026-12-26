// SPDX-License-Identifier: AGPL-3.0-only
//! Pure occurrence-level shuffle. No media or device access.
use std::io::Read;
pub const MAX_OCCURRENCES: usize = 200_000;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Occurrence {
    pub track_id: String,
    pub position: Option<usize>,
}

/// SplitMix64 with rejection sampling for unbiased bounded indices.
/// This is a random playback order, not cryptography.
struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z=self.0;
        z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);
        z^(z>>31)
    }
    fn below(&mut self,n:usize)->usize {
        let bound=n as u64;
        let threshold=bound.wrapping_neg()%bound;
        loop {let r=self.next();if r>=threshold{return (r%bound) as usize}}
    }
}
pub fn random_seed()->Result<u64,String>{
    let mut bytes=[0u8;8];
    std::fs::File::open("/dev/urandom").and_then(|mut file|file.read_exact(&mut bytes)).map_err(|e|e.to_string())?;
    Ok(u64::from_ne_bytes(bytes))
}
pub struct ShuffleCycle {
    occurrences:Vec<Occurrence>,order:Vec<usize>,next:usize,last:usize,rng:Random,
}
impl ShuffleCycle {
    /// The selected occurrence is played first, then all other occurrences
    /// exactly once. Repeated track IDs are intentionally distinct entries.
    pub fn new(occurrences:Vec<Occurrence>,selected:usize,expected:&Occurrence,seed:u64)->Result<Self,String>{
        if occurrences.is_empty()||occurrences.len()>MAX_OCCURRENCES{return Err("Invalid shuffle selection size".into())}
        if occurrences.get(selected)!=Some(expected){return Err("Playback selection changed; choose a track again".into())}
        let mut s=Self{order:(0..occurrences.len()).filter(|&i|i!=selected).collect(),occurrences,next:0,last:selected,rng:Random(seed)};
        s.shuffle();Ok(s)
    }
    fn shuffle(&mut self){
        for i in (1..self.order.len()).rev(){let j=self.rng.below(i+1);self.order.swap(i,j)}
    }
    fn refill(&mut self){
        self.order=(0..self.occurrences.len()).collect();self.next=0;self.shuffle();
        // At repeat-all boundary avoid immediate repeated track when possible,
        // not merely repeated occurrence. Intentional duplicates otherwise stay.
        if let Some(&first)=self.order.first(){
            let last=&self.occurrences[self.last].track_id;
            if &self.occurrences[first].track_id==last{
                if let Some(i)=self.order.iter().position(|&i|&self.occurrences[i].track_id!=last){self.order.swap(0,i)}
            }
        }
    }
    pub fn take(&mut self,repeat_all:bool)->Option<(usize,Occurrence)>{
        if self.next==self.order.len(){if !repeat_all{return None}self.refill()}
        let i=*self.order.get(self.next)?;self.next+=1;self.last=i;Some((i,self.occurrences[i].clone()))
    }
    pub fn preview(&self,limit:usize)->Vec<(usize,Occurrence)>{
        self.order[self.next..].iter().take(limit.min(32)).map(|&i|(i,self.occurrences[i].clone())).collect()
    }
    pub fn remaining(&self)->usize{self.order.len()-self.next}
    pub fn last(&self)->(usize,&Occurrence){(self.last,&self.occurrences[self.last])}
}

#[cfg(test)]
mod tests{
    use super::*;
    fn list(n:usize)->Vec<Occurrence>{(0..n).map(|i|Occurrence{track_id:(i%5).to_string(),position:Some(i)}).collect()}
    #[test]
    fn entire_40k_no_replacement_selected_and_repeat(){
        let v=list(40_000);let selected=39999;let mut s=ShuffleCycle::new(v.clone(),selected,&v[selected],83).unwrap();let mut seen=vec![false;v.len()];seen[selected]=true;
        let first=s.preview(12);assert_eq!(first.len(),12);
        for (i,o) in first{assert_eq!(s.take(false),Some((i,o.clone())));assert!(!seen[i]);seen[i]=true}
        while let Some((i,o))=s.take(false){assert!(!seen[i]);assert_eq!(o,v[i]);seen[i]=true}
        assert!(seen.iter().all(|v|*v));assert_eq!(s.remaining(),0);assert!(s.take(false).is_none());
        let previous=s.last().1.track_id.clone();seen.fill(false);
        let (i,o)=s.take(true).unwrap();assert_ne!(o.track_id,previous);seen[i]=true;
        while let Some((i,_))=s.take(false){assert!(!seen[i]);seen[i]=true}
        assert!(seen.iter().all(|v|*v));
    }
    #[test]
    fn singleton_duplicate_and_stale_selection(){
        let v=list(1);let mut s=ShuffleCycle::new(v.clone(),0,&v[0],1).unwrap();assert!(s.take(false).is_none());assert_eq!(s.take(true),Some((0,v[0].clone())));
        let v=list(12);assert!(ShuffleCycle::new(v.clone(),0,&v[1],1).is_err());
        let mut s=ShuffleCycle::new(v.clone(),5,&v[5],1).unwrap();let mut duplicates=vec![5];
        while let Some((i,o))=s.take(false){if o.track_id=="0"{duplicates.push(i)}}
        duplicates.sort();assert_eq!(duplicates,vec![0,5,10]);
    }
}
