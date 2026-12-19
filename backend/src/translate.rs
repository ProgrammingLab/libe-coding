use axum::Json;
use jev_sdk::{Noul, Question, TypeSafeClient};
use openai_rust_sdk::{CreateResponseRequest, OpenAIClient};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Code {
    code: String,
    lang: String,
}

pub async fn translator_handler(code: Json<Code>) {
    let api_key =
        std::env::var("TYPESAFE_API_KEY").expect("Set TYPESAFE_API_KEY environment variable");
    let jev_client = TypeSafeClient::new(api_key).unwrap();
    let api_key = std::env::var("OPENAI_API_KEY").expect("Set OPENAI_API_KEY environment variable");
    let openai_client = OpenAIClient::new(api_key).unwrap();
    {
        let response = jev_client
            .system_one(
                format!("lang: {}\ncode:\n{}", code.lang, code.lang),
                [(
                    "personal-information",
                    Question::from(Noul::new("Does it contain personal information?")),
                )],
            )
            .await
            .unwrap();

        println!("{}", response.noul("personal-information").unwrap().noul);
    }
    {
        let request = CreateResponseRequest::new_text(
            "gpt-6.2-sol",
            format!("what's this code(lang: {}):\n{}", code.lang, code.code),
        );
        let response = openai_client.create_response_v2(&request).await.unwrap();

        println!("{:?}", response.output[0].content[0].text);
    }
}
