//! Every render path uses one snapshot and one proof-gated source-accounting step.
use crate::tools::explore::{source::{SourceView,file_section_header},dedup::served_ranges_for_file};
use super::{RenderContext,FileBudget,FileSection,read_explore_file,build_whole_source,build_adaptive_section,build_cluster_section,finish_file_section};
use super::super::rank::ExploreFileGroup;
pub(crate) fn prepare_file_section(ctx:&RenderContext<'_>,group:&ExploreFileGroup,budget:&FileBudget)->Result<Option<FileSection>,String> {
 let snapshot=read_explore_file(ctx.project,&group.path)?;let view=SourceView::new(&snapshot.text,ctx.numbered);let raw=SourceView::new(&snapshot.text,false);
 let served=if ctx.dedup {served_ranges_for_file(ctx.prior,&group.path,&snapshot.fingerprint)} else {Vec::new()};
 if !snapshot.stale {match build_adaptive_section(ctx,group,&view,&raw,budget,&served) {
  super::AdaptiveDecision::Source(built)=>return Ok(Some(finish_file_section(group,&snapshot,&view,&raw,built))),
  super::AdaptiveDecision::NoRoom=>return Ok(None),super::AdaptiveDecision::NotApplicable=>{},
 }}
 let built=build_whole_source(ctx,group,&snapshot,&view,budget,&served);
 if let Some(built)=built {return Ok(Some(finish_file_section(group,&snapshot,&view,&raw,built)));}
 if snapshot.stale {
  let header=file_section_header(&group.path,"⚠ changed on disk after the last index sync — source omitted (indexed line ranges no longer match, so a slice could show the wrong code). Read this file directly for current content; the change is picked up on that project's next index sync.");
  return Ok(Some(FileSection{path:group.path.clone(),header,language:String::new(),body:String::new(),pointer:String::new(),ranges:Vec::new(),covered:Vec::new(),fingerprint:snapshot.fingerprint,wanted:Vec::new(),clipped:true,mode:"stale-omitted".into(),full_body:String::new(),full_ranges:Vec::new(),full_proof_ranges:Vec::new(),delivered_ranges:Vec::new(),dedup_saved_chars:0,stale:true}));
 }
 Ok(build_cluster_section(ctx,group,&snapshot.text,budget,served).map(|built|finish_file_section(group,&snapshot,&view,&raw,built)))
}
