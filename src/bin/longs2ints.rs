use std::io;
use std::process::ExitCode;

const HELP: &str = r#"
-h: Prints this help
-l: Endian mode: little(input/output)
-b: Endian mode: big(input/output)
-il: Endian mode: little(input only)
-ib: Endian mode: big(input only)
-ol: Endian mode: little(output only)
-ob: Endian mode: big(output only)
-s: Saturate mode(use i32::MIN or i32::MAX on out of range)
-e: Reject mode(reject too low/too high i64 values)
"#;

use rs_longs2ints::DefaultConvertMode;
use rs_longs2ints::Mode;
use rs_longs2ints::Saturate;

enum Endian {
    Same(Mode),
    InOut(Mode, Mode),
}

struct Config {
    endian: Endian,
    conv_mode: DefaultConvertMode,
}

impl Config {
    fn stdin2qwords2ints2dwords2stdout(&self) -> Result<(), io::Error> {
        let (mode_i, mode_o) = match self.endian {
            Endian::Same(m) => (m, m),
            Endian::InOut(i, o) => (i, o),
        };
        self.conv_mode
            .stdin2qwords2ints2dwords2stdout(mode_i, mode_o)
    }
}

#[derive(Default)]
struct ConfigBuilder {
    endian: Option<Endian>,
    conv_mode: Option<DefaultConvertMode>,
}

impl ConfigBuilder {
    fn build(self) -> Result<Config, io::Error> {
        let endian: Endian = self.endian.ok_or(io::Error::other("endian unspecified"))?;
        let conv_mode: DefaultConvertMode = self
            .conv_mode
            .ok_or(io::Error::other("conv mode unspecified"))?;
        Ok(Config { endian, conv_mode })
    }
}

impl ConfigBuilder {
    fn from_args() -> Result<Option<Self>, io::Error> {
        let mut conv_mode = None;
        let mut mode_in: Option<Mode> = None;
        let mut mode_out: Option<Mode> = None;

        for arg in std::env::args_os().skip(1) {
            let raw: &[u8] = arg.as_encoded_bytes();
            match raw {
                b"-l" => {
                    mode_in = Some(Mode::Le);
                    mode_out = Some(Mode::Le);
                }

                b"-b" => {
                    mode_in = Some(Mode::Be);
                    mode_out = Some(Mode::Be);
                }

                b"-il" => mode_in = Some(Mode::Le),
                b"-ib" => mode_in = Some(Mode::Be),

                b"-ol" => mode_out = Some(Mode::Le),
                b"-ob" => mode_out = Some(Mode::Be),

                b"-s" => conv_mode = Some(DefaultConvertMode::Bounded(Saturate::default())),
                b"-e" => conv_mode = Some(DefaultConvertMode::Reject),

                b"-h" => return Ok(None),

                _ => {
                    return Err(io::Error::other(format!(
                        "unknown argument: {:?}",
                        String::from_utf8_lossy(raw)
                    )));
                }
            }
        }

        let oendian: Option<Endian> = match (mode_in, mode_out) {
            (Some(i), Some(o)) => {
                if i == o {
                    Some(Endian::Same(i))
                } else {
                    Some(Endian::InOut(i, o))
                }
            }
            _ => None,
        };

        let oconv_mode: Option<DefaultConvertMode> = conv_mode;

        Ok(Some(ConfigBuilder {
            endian: oendian,
            conv_mode: oconv_mode,
        }))
    }
}

fn sub() -> Result<(), io::Error> {
    let ocbld: Option<ConfigBuilder> = ConfigBuilder::from_args()?;
    let Some(cbld) = ocbld else {
        eprintln!("usage:");
        eprintln!("{HELP}");
        return Err(io::Error::other("config unknown"));
    };

    let rcfg: Result<Config, _> = cbld.build();
    let Ok(cfg) = rcfg else {
        eprintln!("usage:");
        eprintln!("{HELP}");
        return Err(io::Error::other("config build failure"));
    };

    cfg.stdin2qwords2ints2dwords2stdout()
}

fn main() -> ExitCode {
    sub()
        .map(|_| ExitCode::SUCCESS)
        .unwrap_or_else(|_| ExitCode::FAILURE)
}
