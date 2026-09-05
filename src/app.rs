use gloo_timers::callback::Timeout;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;

const EXAMPLES: &[(&str, &str)] = &[
    (
        "Flowchart",
        "flowchart LR\n    A[Start] --> B{Ready?}\n    B -- yes --> C[Ship it]\n    B -- no --> D[(Fix)]\n    D --> B",
    ),
    (
        "Sequence diagram",
        "sequenceDiagram\n    participant Client\n    participant Server\n    Client->>Server: GET /diagram\n    Server-->>Client: 200 OK\n    Note right of Server: cached",
    ),
    (
        "Class diagram",
        "classDiagram\n    class Shape {\n        +String name\n        +area() float\n    }\n    Shape <|-- Circle\n    Shape <|-- Square",
    ),
    (
        "State diagram",
        "stateDiagram-v2\n    [*] --> Idle\n    Idle --> Parsing: input\n    Parsing --> Idle: ok\n    Parsing --> Error: failure\n    Error --> Idle: fixed",
    ),
    (
        "Entity relationship",
        "erDiagram\n    CUSTOMER ||--o{ ORDER : places\n    ORDER ||--|{ LINE_ITEM : contains\n    CUSTOMER {\n        string name\n        string email\n    }",
    ),
    (
        "Gantt",
        "gantt\n    title Release\n    dateFormat YYYY-MM-DD\n    section Build\n    Parser  :done, a1, 2026-01-01, 10d\n    Render  :active, a2, after a1, 12d",
    ),
    (
        "Pie",
        "pie title Diagram types\n    \"Flowchart\" : 45\n    \"Sequence\" : 30\n    \"Other\" : 25",
    ),
];

pub enum Msg {
    Input(String),
    RenderMermaid,
}

pub struct App {
    input: String,
    mermaid_svg: String,
    error: Option<String>,
    input_timeout_handle: Option<Timeout>,
}

impl Component for App {
    type Message = Msg;

    type Properties = ();

    fn create(_ctx: &Context<Self>) -> Self {
        let input = "flowchart LR; A-->B-->C".to_string();

        let (mermaid_svg, error) = match mermaid_rs_renderer::render(&input) {
            Ok(mermaid_svg) => (mermaid_svg, None),
            Err(e) => (String::new(), Some(e.to_string())),
        };

        Self {
            input,
            mermaid_svg,
            error,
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
                    self.error = None;
                } else {
                    match mermaid_rs_renderer::render(&self.input) {
                        Ok(new_mermaid_svg) => {
                            self.mermaid_svg = new_mermaid_svg;
                            self.error = None;
                        }
                        Err(e) => {
                            self.error = Some(e.to_string());
                        }
                    }
                }

                true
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
            <div class="layout">
                <div class="pane pane-editor">
                    <h2>{"Editor"}</h2>
                    <textarea
                        class="editor-input"
                        defaultvalue={self.input.clone()}
                        onkeyup={input_callback}
                        rows="15"
                    />
                </div>
                <div class="pane pane-diagram">
                    <h2>{"Diagram"}</h2>
                    <div>
                        {Html::from_html_unchecked(AttrValue::from(self.mermaid_svg.as_str()))}
                    </div>
                </div>
                if let Some(error) = &self.error {
                    <div class="pane pane-error error-panel">
                        <h2>{"Error"}</h2>
                        <pre>{error}</pre>
                    </div>
                }
                <div class="pane pane-examples examples-panel">
                    <h2>{"Examples"}</h2>
                    {
                        EXAMPLES
                            .iter()
                            .map(|(name, snippet)| {
                                html! {
                                    <div class="example" key={*name}>
                                        <h3>{name}</h3>
                                        <pre>{snippet}</pre>
                                    </div>
                                }
                            })
                            .collect::<Html>()
                    }
                </div>
            </div>
        }
    }
}

#[cfg(test)]
mod tests {
    use super::EXAMPLES;

    #[test]
    fn examples_render() {
        for (name, snippet) in EXAMPLES {
            if let Err(e) = mermaid_rs_renderer::render(snippet) {
                panic!("example {name} failed to render: {e}");
            }
        }
    }
}
