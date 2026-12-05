//! The declared addresses equal Node's `src/declared-paths-pure.js` and `path.isAbsolute`:
//! directories (env, config key, default), the listening endpoint (host exposure, port from the
//! environment, listeners), the config flag, and the OS-conventional config file on the three
//! platforms, each under both path rules. A refusal is compared by its exact message.

use ctxroute_jsvalue::{JsStr, JsValue, object};
use ctxroute_oracle::testkit::{Judge, case};
use ctxroute_paths::absolute;
use ctxroute_paths::declared::{self, Endpoint};

fn s(t: &str) -> JsValue {
    JsValue::from(t)
}

const RULES: [(&str, fn(&JsStr) -> bool); 2] = [("win32", absolute::win32), ("posix", absolute::posix)];

fn strs(list: Vec<JsStr>) -> JsValue {
    JsValue::Array(list.into_iter().map(JsValue::String).collect())
}

fn endpoint_value(e: &Endpoint) -> JsValue {
    object(vec![("host", JsValue::String(e.host.clone())), ("port", JsValue::Number(e.port)), ("listeners", e.listeners.map_or(JsValue::Undefined, JsValue::Number))])
}

const PATHS: [&str; 14] = ["", "/", "/a", "\\", "\\\\srv\\share", "C:\\x", "c:/x", "C:x", "C:", "rel", "./x", "~/x", "1:\\x", "\u{e9}:\\x"];

#[test]
fn is_absolute_equals_node() {
    let mut j = Judge::spawn();
    for p in PATHS {
        for (rule, f) in RULES {
            j.check("paths.isAbsolute", rule, vec![s(rule), s(p)], Ok(JsValue::Bool(f(&p.into()))));
        }
    }
    j.floor("win32", 2);
    j.floor("posix", 2);
}

#[test]
fn directories_and_flag_equal_node() {
    let mut j = Judge::spawn();
    let envs = ["~", "\"\"", "\"/env/dir\"", "5"];
    let declared = ["~", "null", "\"\"", "\"/abs\"", "\"C:\\\\abs\"", "\"rel/dir\"", "7", "[\"/a\"]"];
    for (rule, f) in RULES {
        for env in envs {
            for d in declared {
                let o = object(vec![("envDir", case(env)), ("declared", case(d)), ("defaultDir", s("/default")), ("configKey", s("stateDir"))]);
                let mine = declared::resolve_declared_dir(&case(env), &|| case(d), &s("/default"), &s("stateDir"), &f);
                j.check("paths.declared", "resolveDeclaredDir", vec![s("resolveDeclaredDir"), o, s(rule)], mine);
            }
        }
        let argvs = [
            "[]", "5", "[\"node\",\"x.js\"]", "[\"--ctxroute-config\"]", "[\"--ctxroute-config\",\"\"]", "[\"--ctxroute-config\",\"-v\"]",
            "[\"--ctxroute-config\",\"rel.json\"]", "[\"--ctxroute-config\",\"/etc/c.json\"]", "[\"--ctxroute-config\",\"C:\\\\c.json\"]",
            "[\"--ctxroute-config\",\"/a\",\"--ctxroute-config\",\"/b\"]", "[\"--ctxroute-config\",9]",
        ];
        for argv in argvs {
            let mine = declared::config_path_argument(&case(argv), &f).map(|o| o.map_or(JsValue::Undefined, JsValue::String));
            j.check("paths.declared", "configPathArgument", vec![s("configPathArgument"), object(vec![("argv", case(argv))]), s(rule)], mine);
        }
    }
    j.floor("resolveDeclaredDir", 7);
    j.floor("configPathArgument", 7);
}

#[test]
fn endpoint_equals_node() {
    let mut j = Judge::spawn();
    let https = [
        "~", "null", "5", "[]", "\"x\"", "{}", "{\"host\":\"LOCALHOST\",\"port\":9000,\"listeners\":2}", "{\"host\":\"\"}", "{\"host\":7}",
        "{\"host\":\"0.0.0.0\"}", "{\"host\":\"::\"}", "{\"host\":\"::0\"}", "{\"host\":\"198.51.100.7\"}", "{\"host\":\"10.0.0.1\"}", "{\"host\":\"172.16.0.1\"}",
        "{\"host\":\"172.32.0.1\"}", "{\"host\":\"172.31.255.255\"}", "{\"host\":\"172.15.0.1\"}", "{\"host\":\"192.169.0.1\"}", "{\"host\":\"169.253.0.1\"}", "{\"host\":\"11.0.0.1\"}", "{\"host\":\"126.0.0.1\"}", "{\"host\":\"192.168.1.1\"}", "{\"host\":\"169.254.1.1\"}", "{\"host\":\"256.1.1.1\"}", "{\"host\":\"1.2.3\"}",
        "{\"host\":\"2001:db8::1\"}", "{\"host\":\"::1\"}", "{\"host\":\"FE80::1\"}", "{\"host\":\"fd00::1\"}", "{\"host\":\"127.0.0.1\",\"port\":0}",
        "{\"port\":65535}", "{\"port\":65536}", "{\"port\":\"80\"}", "{\"port\":80.5}", "{\"listeners\":0}", "{\"listeners\":256}", "{\"listeners\":257}",
        "{\"listeners\":1.5}", "{\"listeners\":null,\"port\":null,\"host\":null}", "{\"host\":\"0.0.0.0\",\"port\":0}", "{\"host\":\"\u{0661}.2.3.4\"}",
    ];
    let env_ports = ["~", "\"\"", "\"9100\"", "\" 9100 \"", "\"0x10\"", "\"0\"", "\"70000\"", "\"abc\"", "5"];
    for h in https {
        for p in env_ports {
            let o = object(vec![("http", case(h)), ("envPort", case(p))]);
            let mine = declared::resolve_declared_http(&|| case(h), &case(p)).map(|e| endpoint_value(&e));
            j.check("paths.declared", "resolveDeclaredHttp", vec![s("resolveDeclaredHttp"), o, s("posix")], mine);
        }
    }
    j.floor("resolveDeclaredHttp", 25);
    for (host, port, listeners) in [("127.0.0.1", 8787.0, Some(3.0)), ("h", 1.0, None), ("h", 2.0, Some(0.0)), ("h", 2.0, Some(1.0))] {
        let e = Endpoint { host: host.into(), port, listeners };
        let mine = JsValue::Array(declared::listen_endpoints(&e).into_iter().map(|(h, p)| object(vec![("host", JsValue::String(h)), ("port", JsValue::Number(p))])).collect());
        let mut call = endpoint_value(&e);
        if listeners.is_none() {
            call = object(vec![("host", s(host)), ("port", JsValue::Number(port))]);
        }
        j.check("paths.declared", "listenEndpoints", vec![s("listenEndpoints"), call, s("posix")], Ok(mine));
    }
    j.floor("listenEndpoints", 3);
}

#[test]
fn conventional_config_equals_node() {
    let mut j = Judge::spawn();
    let envs = ["{}", "{\"APPDATA\":\"C:\\\\Users\\\\u\\\\AppData\\\\Roaming\"}", "{\"APPDATA\":\"rel\"}", "{\"APPDATA\":\"\"}", "{\"XDG_CONFIG_HOME\":\"/x/cfg\"}", "{\"XDG_CONFIG_HOME\":\"cfg\"}", "{\"APPDATA\":\"/w\",\"XDG_CONFIG_HOME\":\"/x\"}"];
    let homes = ["\"/work\"", "\"C:\\\\Users\\\\u\"", "\"rel\"", "\"\"", "~", "5"];
    for platform in ["win32", "darwin", "linux", "freebsd"] {
        for env in envs {
            for home in homes {
                for (rule, f) in RULES {
                    let o = object(vec![("platform", s(platform)), ("env", case(env)), ("home", case(home))]);
                    let mine = declared::conventional_config_parts(&s(platform), &case(env), &case(home), &f).map(strs);
                    j.check("paths.declared", "conventionalConfigParts", vec![s("conventionalConfigParts"), o, s(rule)], mine);
                }
            }
        }
    }
    j.floor("conventionalConfigParts", 12);
    let mine = object(vec![
        ("MAX_LISTENERS", JsValue::Number(declared::MAX_LISTENERS)),
        ("DEFAULT_LISTENERS", JsValue::Number(declared::DEFAULT_LISTENERS)),
        ("APP_DIR_NAME", s(declared::APP_DIR_NAME)),
        ("CONFIG_FILE_NAME", s(declared::CONFIG_FILE_NAME)),
        ("STATE_DIR_KEY", s(declared::STATE_DIR_KEY)),
        ("DOCS_DIR_KEY", s(declared::DOCS_DIR_KEY)),
        ("SESSION_DOCS_DIR_KEY", s(declared::SESSION_DOCS_DIR_KEY)),
        ("HTTP_KEY", s(declared::HTTP_KEY)),
        ("HTTP_PORT_ENV", s(declared::HTTP_PORT_ENV)),
        ("DEFAULT_HTTP_HOST", s(declared::DEFAULT_HTTP_HOST)),
        ("DEFAULT_HTTP_PORT", JsValue::Number(declared::DEFAULT_HTTP_PORT)),
        ("CONFIG_FLAG", s(declared::CONFIG_FLAG)),
    ]);
    j.check("paths.constants", "constants", vec![], Ok(mine));
}
