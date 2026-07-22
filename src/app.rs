use gloo_timers::callback::Timeout;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

pub enum Msg {
    Input(String),
    RenderMermaid,
}

pub struct App {
    input: String,
    mermaid_svg: String,
    input_timeout_handle: Option<Timeout>,
}

impl Component for App {
    type Message = Msg;

    type Properties = ();

    fn create(_ctx: &Context<Self>) -> Self {
        let input = "flowchart LR; A-->B-->C".to_string();
        let mermaid_svg = mermaid_rs_renderer::render(&input).unwrap_or_else(|e| e.to_string());

        Self {
            input,
            mermaid_svg,
            input_timeout_handle: None,
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Input(new_input) => {
                if self.input != new_input {
                    self.input = new_input;

                    let link = ctx.link().clone();

                    self.input_timeout_handle = Some(Timeout::new(50, move || {
                        link.send_message(Msg::RenderMermaid);
                    }));
                }

                false
            }
            Msg::RenderMermaid => {
                if self.input.is_empty() {
                    self.mermaid_svg.clear();
                    true
                } else {
                    match mermaid_rs_renderer::render(&self.input) {
                        Ok(new_mermaid_svg) => {
                            self.mermaid_svg = new_mermaid_svg;
                        }
                        Err(e) => {
                            self.mermaid_svg = e.to_string();
                        }
                    }

                    true
                }
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let input_callback = ctx.link().callback(|e: KeyboardEvent| {
            let input: HtmlTextAreaElement = e.target_unchecked_into();
            let value = input.value();
            Msg::Input(value)
        });

        html! {
            <div class="flex-container">
                <div class="column">
                    <h2>{"Editor"}</h2>
                    <textarea
                        defaultvalue={self.input.clone()}
                        onkeyup={input_callback}
                        rows="15"
                        cols="70"
                    />
                </div>
                <div class="column">
                    <h2>{"Diagram"}</h2>
                    <div>
                        {Html::from_html_unchecked(AttrValue::from(self.mermaid_svg.as_str()))}
                    </div>
                </div>
            </div>
        }
    }
}
