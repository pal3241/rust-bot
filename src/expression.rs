use serde::Deserialize;
#[derive(Deserialize)]
struct Catalog{assets:Vec<Asset>,policy:Policy}
#[derive(Deserialize)]
struct Policy{top_k:usize,min_candidate_score:f32}
#[derive(Deserialize)]
struct Asset{id:String,kind:String,value:String,emotion:String,intents:Vec<String>,min_intensity:f32,max_intensity:f32,tags:Vec<String>,priority:f32,owner_affinity:f32,safe:bool}
pub fn select_emoji(emotion:&str,intent:&str,intensity:f32)->Option<String>{
 let catalog:Catalog=serde_json::from_str(include_str!("../config/expressions.json")).ok()?;
 let emotion=emotion.trim().to_lowercase();let intent=intent.trim().to_lowercase();let intensity=intensity.clamp(0.0,1.0);
 let mut scored:Vec<(&Asset,f32)>=catalog.assets.iter().filter(|a|a.kind=="emoji"&&a.safe).filter_map(|a|{
  if a.emotion!=emotion{return None;}
  let emotion_score=1.0;
  let intent_score=if a.intents.iter().any(|v|v==&intent){1.0}else{0.0};
  let intensity_score=if (a.min_intensity..=a.max_intensity).contains(&intensity){1.0}else{0.0};
  let diversity_score=if a.tags.is_empty(){0.0}else{1.0};
  let score=0.42*emotion_score+0.27*intent_score+0.14*intensity_score+0.10*diversity_score+0.04*a.priority.clamp(0.0,1.0)+0.03*a.owner_affinity.clamp(0.0,1.0);
  (score>=catalog.policy.min_candidate_score).then_some((a,score))
 }).collect();
 scored.sort_by(|a,b|b.1.total_cmp(&a.1));scored.truncate(catalog.policy.top_k);
 scored.first().map(|(a,_)|{let _=&a.id;a.value.clone()})
}

#[cfg(test)]
mod tests {
 use super::select_emoji;
 #[test]
 fn selects_matching_emotion() {
  assert_eq!(select_emoji("happy","greeting",0.8).as_deref(),Some("😊"));
 }
 #[test]
 fn unrelated_emotion_has_no_candidate() {
  assert_eq!(select_emoji("fearful","greeting",0.8),None);
 }
 #[test]
 fn clamps_intensity_and_keeps_safe_catalog() {
  assert_eq!(select_emoji("thinking","analysis",5.0).as_deref(),Some("🤔"));
 }
}
