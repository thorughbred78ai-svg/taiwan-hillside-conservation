
// Debris-flow / landslide evacuation planning from caller-supplied inputs.
// Concept reference: international MIT early-warning/evacuation examples
// (sensor/rainfall risk grading, safe zones, evacuation routes);
// no third-party code copied. Not an official warning or evacuation order.
use axum::{http::StatusCode, response::{IntoResponse, Json}};
use serde::Deserialize;
#[derive(Deserialize)]
pub struct RouteSeg{pub id:String,#[serde(default)]pub blocked:Option<bool>,#[serde(default)]pub debris_depth_m:Option<f64>}
#[derive(Deserialize)]
pub struct SafeZone{pub id:String,pub capacity:f64,#[serde(default)]pub occupied:Option<f64>}
#[derive(Deserialize)]
pub struct EvacInput{#[serde(default)]pub rain_1h_mm:Option<f64>,#[serde(default)]pub rain_24h_mm:Option<f64>,#[serde(default)]pub soil_moisture_pct:Option<f64>,#[serde(default)]pub tilt_deg:Option<f64>,#[serde(default)]pub vibration:Option<f64>,#[serde(default)]pub population:Option<f64>,#[serde(default)]pub routes:Vec<RouteSeg>,#[serde(default)]pub safe_zones:Vec<SafeZone>}
pub fn compute(i:&EvacInput)->Result<serde_json::Value,String>{
 let mut score=0.0; let mut wsum=0.0; let mut missing=vec![];
 fn add(name:&'static str,v:Option<f64>,w:f64,scale:f64,score:&mut f64,wsum:&mut f64,missing:&mut Vec<&'static str>){
   match v{Some(x) if x.is_finite()&&x>=0.0=>{*score+=(x/scale).min(1.0)*w;*wsum+=w;} _=>missing.push(name)}
 }
 add("rain_1h_mm",i.rain_1h_mm,30.0,50.0,&mut score,&mut wsum,&mut missing);
 add("rain_24h_mm",i.rain_24h_mm,30.0,200.0,&mut score,&mut wsum,&mut missing);
 add("soil_moisture_pct",i.soil_moisture_pct,20.0,60.0,&mut score,&mut wsum,&mut missing);
 add("tilt_deg",i.tilt_deg,10.0,5.0,&mut score,&mut wsum,&mut missing);
 add("vibration",i.vibration,10.0,1.0,&mut score,&mut wsum,&mut missing);
 if wsum==0.0{return Err("cannot_judge: no rainfall/sensor input; absence is not safety".into())}
 let normalized=score/wsum*100.0;
 let level=if normalized>=75.0{"critical"}else if normalized>=50.0{"high"}else if normalized>=25.0{"moderate"}else{"low"};
 let routes:Vec<_>=i.routes.iter().map(|r|{
   let status=if r.blocked==Some(true)||r.debris_depth_m.map(|d|d>=0.30).unwrap_or(false){"avoid"}else if r.blocked==Some(false)&&r.debris_depth_m.map(|d|d<0.30).unwrap_or(false){"passable_estimate"}else{"cannot_judge"};
   serde_json::json!({"id":r.id,"status":status})
 }).collect();
 let zones:Vec<_>=i.safe_zones.iter().map(|z|{
   let occ=z.occupied.unwrap_or(0.0); let free=(z.capacity-occ).max(0.0);
   serde_json::json!({"id":z.id,"capacity":z.capacity,"occupied":z.occupied,"free_capacity":if z.occupied.is_some(){serde_json::json!(free)}else{serde_json::json!(null)},"status":if z.occupied.is_none(){"cannot_judge"}else if free>0.0{"has_capacity"}else{"full"}})
 }).collect();
 let total_free:Option<f64>=if i.safe_zones.iter().all(|z|z.occupied.is_some())&&!i.safe_zones.is_empty(){Some(i.safe_zones.iter().map(|z|(z.capacity-z.occupied.unwrap()).max(0.0)).sum())}else{None};
 let capacity_status=match(i.population,total_free){(Some(p),Some(f)) if f>=p=>"sufficient_estimate",(Some(_),Some(_))=>"insufficient",(Some(_),None)|(_,_)=>"cannot_judge"};
 Ok(serde_json::json!({"method":"transparent weighted rainfall/sensor heuristic (not official thresholds)","risk_score":normalized,"risk_level":level,"coverage_weight":wsum,"missing":missing,"routes":routes,"safe_zones":zones,"capacity_status":capacity_status,"recommended_action":if level=="critical"||level=="high"{"prepare_evacuation_and_seek_official_guidance"}else{"monitor_official_alerts"},"evidence":"caller_supplied","note_zh":"非官方土石流警戒或疏散命令，缺值cannot_judge不代表安全，緊急狀況依官方指示","note_en":"Not an official debris-flow warning or evacuation order; cannot_judge is not safety; follow official guidance"}))
}
pub async fn api_evac(Json(i):Json<EvacInput>)->impl IntoResponse{match compute(&i){Ok(v)=>Json(v).into_response(),Err(e)=>(StatusCode::UNPROCESSABLE_ENTITY,Json(serde_json::json!({"status":"cannot_judge","error":e}))).into_response()}}
#[cfg(test)]mod tests{use super::*;#[test]fn high_risk(){let i=EvacInput{rain_1h_mm:Some(50.0),rain_24h_mm:Some(200.0),soil_moisture_pct:None,tilt_deg:None,vibration:None,population:Some(10.0),routes:vec![RouteSeg{id:"r1".into(),blocked:Some(true),debris_depth_m:None}],safe_zones:vec![SafeZone{id:"z1".into(),capacity:100.0,occupied:Some(20.0)}]};let o=compute(&i).unwrap();assert_eq!(o["risk_level"],"critical");assert_eq!(o["routes"][0]["status"],"avoid");}
#[test]fn empty_cannot_judge(){let i=EvacInput{rain_1h_mm:None,rain_24h_mm:None,soil_moisture_pct:None,tilt_deg:None,vibration:None,population:None,routes:vec![],safe_zones:vec![]};assert!(compute(&i).is_err());}}
