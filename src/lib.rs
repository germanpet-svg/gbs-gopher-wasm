use worker::*;

const HTML_TEMPLATE_START: &str = r#"<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>GBS ULTRA-LIGHT EDUCATION NODE</title>
    <style>
        body { font-family: monospace; background: #ffffff; color: #000000; padding: 20px; font-size: 16px; line-height: 1.4; }
        pre { margin: 0; white-space: pre-wrap; }
        a { color: #0000ee; text-decoration: none; font-weight: bold; }
        a:hover { text-decoration: underline; }
    </style>
</head>
<body>
<pre>"#;

const HTML_TEMPLATE_END: &str = r#"</pre>
</body>
</html>"#;

#[event(fetch)]
pub async fn main(req: Request, _env: Env, _ctx: worker::Context) -> Result<Response> {
    let path = req.path();
    let selector = path.trim_matches('/');

    match selector {
        "" | "gophermap" => {
            let mut html = String::new();
            html.push_str(HTML_TEMPLATE_START);
            html.push_str("===================================================================\n");
            html.push_str("            🧬 GBS ULTRA-LIGHT EDUCATION NODE (WASM) 🧬            \n");
            html.push_str("===================================================================\n\n");
            html.push_str("[ NUESTRA VISIÓN / OUR VISION ]\n");
            html.push_str("Este nodo experimental está diseñado para democratizar el acceso\n");
            html.push_str("al conocimiento técnico y científico sin barreras tecnológicas.\n\n");
            html.push_str("By using the Gopher architecture over WebAssembly (Cloudflare Workers),\n");
            html.push_str("we eliminate heavy JS, trackers, and bloat for ultra-low power E-ink devices.\n\n");
            html.push_str("-----------------------------------------------------------------\n");
            html.push_str("📂 <a href=\"/biologia\">Sección 1: Biología Molecular y Genética</a>\n");
            html.push_str("📂 Sección 2: Manuales Técnicos (Próximamente)\n");
            html.push_str("🛠️ <a href=\"/codigo\">Sección 3: Instrucciones de Despliegue</a>\n\n");
            html.push_str("-----------------------------------------------------------------\n");
            html.push_str("ℹ️ <a href=\"/acerca_de.txt\">Acerca de GBS Core Lab y Contacto / About</a>\n\n");
            html.push_str("===================================================================\n");
            html.push_str("Serverless Architecture | Powered by Rust + Wasm | 2026 Tech.");
            html.push_str(HTML_TEMPLATE_END);

            let headers = Headers::new();
            Ok(Response::from_html(html)?.with_headers(headers))
        },
        
        "biologia" => {
            let mut html = String::new();
            html.push_str(HTML_TEMPLATE_START);
            html.push_str("===================================================================\n");
            html.push_str("               🧬 BIOLOGÍA MOLECULAR Y GENÉTICA 🧬                 \n");
            html.push_str("===================================================================\n\n");
            html.push_str("📄 <a href=\"/biologia/cap1.txt\">Capítulo 1: Introducción a la Estructura del ADN</a>\n\n");
            html.push_str("⬅️ <a href=\"/\">Volver al Menú Principal / Back</a>");
            html.push_str(HTML_TEMPLATE_END);

            Ok(Response::from_html(html)?)
        },

        "biologia/cap1.txt" => {
            let texto_cap1 = r#"===================================================================
CAPÍTULO 1: INTRODUCCIÓN A LA ESTRUCTURA DEL ADN
===================================================================

El Ácido Desoxirribonucleico (ADN) es la molécula que contiene las
instrucciones genéticas usadas en el desarrollo y funcionamiento de
todos los organismos vivos.

Estructura de Doble Hélice:
---------------------------
Propuesta originalmente por James Watson y Francis Crick en 1953, la
molécula de ADN consiste en dos cadenas que serpentean una alrededor
de la otra como una escalera de caracol.

[ <a href="/biologia">Volver a los Capítulos</a> ] | [ <a href="/">Inicio</a> ]
"#;
            let mut html = String::new();
            html.push_str(HTML_TEMPLATE_START);
            html.push_str(texto_cap1);
            html.push_str(HTML_TEMPLATE_END);
            Ok(Response::from_html(html)?)
        },

        "codigo" => {
            let repo_texto = r#"===================================================================
             🛠️ DESPLIEGA TU PROPIO NODO LIGERO WASM
===================================================================

Este proyecto corre de forma gratuita y global en Cloudflare Workers
usando Rust compilado a WebAssembly. Al pesar menos de 20KB, es ideal
para lectores de tinta electrónica (E-ink).

¿Cómo clonar este proyecto exacto?
------------------------------------
Puedes ver y descargar el código completo directamente desde nuestro
repositorio público en GitHub:

👉 https://github.com/germanpet-svg/gbs-gopher-wasm

O clonarlo directamente desde tu terminal usando:
$ git clone https://github.com/germanpet-svg/gbs-gopher-wasm.git

-------------------------------------------------------------------
This model is completely decentralized. You can host full books
and scientific papers for legacy hardware at zero infrastructure cost.
"#;
            let mut html = String::new();
            html.push_str(HTML_TEMPLATE_START);
            html.push_str(repo_texto);
            html.push_str("\n[ <a href=\"/\">Volver al Inicio</a> ]");
            html.push_str(HTML_TEMPLATE_END);
            Ok(Response::from_html(html)?)
        },

        "acerca_de.txt" => {
            let contacto = r#"===================================================================
                  GBS CORE LAB - CONTACTO (WASM NODE)
===================================================================
Genetics Bio Services CC
Maracaibo, Estado Zulia, Venezuela.
Contacto: germanpet@globalbiosupplies.com

[ <a href="/">Volver al Inicio</a> ]
"#;
            let mut html = String::new();
            html.push_str(HTML_TEMPLATE_START);
            html.push_str(contacto);
            html.push_str(HTML_TEMPLATE_END);
            Ok(Response::from_html(html)?)
        },

        _ => Ok(Response::error("Recurso no encontrado", 404)?),
    }
}