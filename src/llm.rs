use crate::{config::Config,error::SenaError};use reqwest::Client;use serde::{Deserialize,Serialize};use serde_json::Value;use std::time::Duration;
#[derive(Clone)]pub struct LlmClient{http:Client,cfg:Config}
#[derive(Clone,Serialize,Deserialize)]pub struct ChatMessage{pub role:String,#[serde(skip_serializing_if="Option::is_none")]pub content:Option<String>,#[serde(skip_serializing_if="Option::is_none")]pub tool_calls:Option<Vec<ToolCall>>,#[serde(skip_serializing_if="Option::is_none")]pub tool_call_id:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct ToolCall{pub id:String,#[serde(rename="type")]pub kind:String,pub function:ToolFunction}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct ToolFunction{pub name:String,pub arguments:String}
#[derive(Deserialize)]struct ApiResponse{choices:Vec<Choice>}#[derive(Deserialize)]struct Choice{message:ChatMessage}
impl LlmClient{
 pub fn new(cfg:Config)->Result<Self,SenaError>{Ok(Self{http:Client::builder().timeout(Duration::from_secs(45)).build()?,cfg})}
 pub async fn complete(&self,msg:&[ChatMessage],tools:&[Value])->Result<ChatMessage,SenaError>{let mut body=serde_json::json!({"model":self.cfg.model,"messages":msg,"temperature":0.7});if !tools.is_empty(){body["tools"]=Value::Array(tools.to_vec());body["tool_choice"]=Value::String("auto".into());}
 let res=self.http.post(format!("{}/chat/completions",self.cfg.base_url.trim_end_matches('/'))).bearer_auth(&self.cfg.api_key).header(reqwest::header::ACCEPT, "application/json").header(reqwest::header::ACCEPT_ENCODING, "identity").header(reqwest::header::CONNECTION, "close").json(&body).send().await?;let status=res.status();
 let content_type=res.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v|v.to_str().ok()).unwrap_or("unknown").to_owned();
 let request_id=res.headers().get("x-request-id").or_else(||res.headers().get("x-openrouter-id")).and_then(|v|v.to_str().ok()).unwrap_or("unavailable").to_owned();
 let content_encoding=res.headers().get(reqwest::header::CONTENT_ENCODING).and_then(|v|v.to_str().ok()).unwrap_or("identity").to_owned();
 let content_length=res.headers().get(reqwest::header::CONTENT_LENGTH).and_then(|v|v.to_str().ok()).unwrap_or("unknown").to_owned();
 let transfer_encoding=res.headers().get(reqwest::header::TRANSFER_ENCODING).and_then(|v|v.to_str().ok()).unwrap_or("none").to_owned();
 let server=res.headers().get(reqwest::header::SERVER).and_then(|v|v.to_str().ok()).unwrap_or("unknown").to_owned();
 let raw=res.text().await.map_err(|e|SenaError::Provider(format!("HTTP {status}: failed to read provider response body (content-type: {content_type}, content-encoding: {content_encoding}, content-length: {content_length}, transfer-encoding: {transfer_encoding}, server: {server}, request-id: {request_id}): {}",e.without_url())))?;
 let v:Value=serde_json::from_str(&raw).map_err(|e|{
  let preview:String=raw.chars().take(800).collect();
  SenaError::Provider(format!("HTTP {status}: invalid JSON response: {e}; body: {preview}"))
 })?;
 if !status.is_success(){return Err(SenaError::Provider(format!("HTTP {status}: {}",v.get("error").unwrap_or(&v))))}
 serde_json::from_value::<ApiResponse>(v).map_err(|e|SenaError::Provider(e.to_string()))?.choices.into_iter().next().map(|c|c.message).ok_or_else(||SenaError::Provider("empty choices".into()))}
}

#[cfg(test)]
mod tests {
 use super::*;
 use serde_json::json;
 use wiremock::{matchers::{method,path},Mock,MockServer,ResponseTemplate};
 fn config(base_url:String)->Config{
  Config{discord_token:"test".into(),api_key:"test-key".into(),model:"test-model".into(),base_url,klipy_api_key:None,owner_id:None,memory_file:":memory:".into(),max_tool_rounds:2}
 }
 #[tokio::test]
 async fn parses_mocked_chat_completion(){
  let server=MockServer::start().await;
  Mock::given(method("POST")).and(path("/v1/chat/completions"))
   .respond_with(ResponseTemplate::new(200).set_body_json(json!({"choices":[{"message":{"role":"assistant","content":"hello from mock"}}]})))
   .mount(&server).await;
  let client=LlmClient::new(config(format!("{}/v1",server.uri()))).unwrap();
  let result=client.complete(&[ChatMessage{role:"user".into(),content:Some("hello".into()),tool_calls:None,tool_call_id:None}],&[]).await.unwrap();
  assert_eq!(result.content.as_deref(),Some("hello from mock"));
 }
 #[tokio::test]
 async fn reports_mocked_provider_http_error(){
  let server=MockServer::start().await;
  Mock::given(method("POST")).and(path("/v1/chat/completions"))
   .respond_with(ResponseTemplate::new(429).set_body_json(json!({"error":{"message":"rate limit"}})))
   .mount(&server).await;
  let client=LlmClient::new(config(format!("{}/v1",server.uri()))).unwrap();
  let error=client.complete(&[],&[]).await.unwrap_err();
  assert!(error.to_string().contains("429"));
 }
}
