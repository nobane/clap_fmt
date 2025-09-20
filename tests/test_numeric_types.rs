use clap::Parser;
use clap_fmt::FmtArgs;
use serde::Serialize;

#[derive(Parser, Debug, Serialize)]
struct CliWithNumbers {
    #[arg(short, long)]
    int_val: i32,

    #[arg(short, long)]
    uint_val: u64,

    #[arg(short, long)]
    float_val: f32,

    #[arg(long)]
    optional_num: Option<i64>,
}

#[test]
fn test_numeric_types() {
    let cli = CliWithNumbers {
        int_val: -42,
        uint_val: 9999,
        float_val: 1.37,
        optional_num: Some(-1000),
    };

    let result = cli.to_args();
    // Note: f32 has precision issues, so we need to use the exact serialized value
    assert_eq!(
        result,
        vec![
            "--int-val",
            "-42",
            "--uint-val",
            "9999",
            "--float-val",
            "1.3700000047683716",
            "--optional-num",
            "-1000"
        ]
    );
}

#[test]
fn test_numeric_edge_cases() {
    let cli = CliWithNumbers {
        int_val: i32::MIN,
        uint_val: u64::MAX,
        float_val: 0.0,
        optional_num: None,
    };

    let result = cli.to_args();
    assert_eq!(
        result,
        vec![
            "--int-val",
            &i32::MIN.to_string(),
            "--uint-val",
            &u64::MAX.to_string(),
            "--float-val",
            "0"
        ]
    );
}

#[test]
fn test_different_numeric_types() {
    #[derive(Parser, Debug, Serialize)]
    struct MoreNumbers {
        #[arg(long)]
        i8_val: i8,

        #[arg(long)]
        i16_val: i16,

        #[arg(long)]
        u8_val: u8,

        #[arg(long)]
        u16_val: u16,

        #[arg(long)]
        u32_val: u32,

        #[arg(long)]
        f64_val: f64,
    }

    let cli = MoreNumbers {
        i8_val: -128,
        i16_val: -32768,
        u8_val: 255,
        u16_val: 65535,
        u32_val: 4294967295,
        f64_val: 9.012345678,
    };

    let result = cli.to_args();
    assert_eq!(
        result,
        vec![
            "--i8-val",
            "-128",
            "--i16-val",
            "-32768",
            "--u8-val",
            "255",
            "--u16-val",
            "65535",
            "--u32-val",
            "4294967295",
            "--f64-val",
            "9.012345678"
        ]
    );
}
