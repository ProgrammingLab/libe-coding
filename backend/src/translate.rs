use axum::Json;
use jev_sdk::{Noul, Question, TypeSafeClient};
use openai_rust_sdk::{CreateResponseRequest, OpenAIClient, models::WebSearchBuilder};
use serde::{Deserialize, Serialize};
use serde_json::{json, to_value};

use crate::jev_question::QUESTIONS;

#[derive(Debug, Serialize, Deserialize)]
pub struct Code {
    code: String,
    lang: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Output {
    code: String,
    has_problem: bool,
}

pub async fn translator_handler(Json(code): Json<Code>) -> Result<Json<Code>, String> {
    let api_key =
        std::env::var("TYPESAFE_API_KEY").expect("Set TYPESAFE_API_KEY environment variable");
    let jev_client = TypeSafeClient::new(api_key).unwrap();
    let api_key = std::env::var("OPENAI_API_KEY").expect("Set OPENAI_API_KEY environment variable");
    let openai_client = OpenAIClient::new(api_key).unwrap();

    let qi = {
        let response = jev_client
            .system_one(
                format!("lang: {}\ncode:\n{}", code.lang, code.code),
                QUESTIONS
                    .iter()
                    .enumerate()
                    .map(|(i, q)| (i.to_string(), Question::from(Noul::new(*q))))
                    .collect::<Vec<_>>(),
            )
            .await
            .unwrap();

        let mut max_index = 10000;
        let mut max_res = 0.0;
        for (i, _) in QUESTIONS.iter().enumerate() {
            let res = response.noul(&i.to_string()).unwrap().noul;
            if res > 0.9 {
                return Err("配信に不適切な要素が含まれています。".to_string());
            }
            if res < 0.1 {
                continue;
            }
            if max_res < res {
                max_res = res;
                max_index = i;
            }
        }
        max_index
    };
    {
        let schema = json!({
            "type": "object",
            "properties": {
                "code":  { "type": "string" },
                "has_problem":   { "type": "boolean" }
            },
            "required": ["code", "has_problem"],
            "additionalProperties": false
        });

        let md = std::fs::read_to_string("The Mugi Book.md").unwrap();
        let additional_q = if qi < 13 {
            format!(
                "<additional_question>{}</additional_question>",
                QUESTIONS[qi]
            )
        } else {
            String::new()
        };
        let additional_a = if qi < 13 {
            "また、additional_questionにYesなら、has_problemをtrueにしてください。".to_string()
        } else {
            "has_problemはfalseで出力してください".to_string()
        };
        let request = CreateResponseRequest::new_text("gpt-6.2-sol", format!("<reference>{}</reference>\n<lang>{}</lang>\n<code>{}</code>{}", md, code.lang, code.code, additional_q))
        .with_instructions(format!("ユーザーの書いたcodeを、referenceに従ってMugi言語に翻訳してください。mugi言語はcodeに出力してください。{}", additional_a))
        .with_enhanced_tools(vec![WebSearchBuilder::new().build()])
        .with_strict_json_schema("output", schema);

        let response = openai_client
            .responses_v2()
            .create_response(&request)
            .await
            .unwrap();
        let output: Output = serde_json::from_str(&response.output_text()).unwrap();
        if output.has_problem {
            return Err("配信に不適切な要素が含まれています。".to_string());
        }
        Ok(Json(Code {
            code: output.code,
            lang: "mugi".to_string(),
        }))
    }
}
