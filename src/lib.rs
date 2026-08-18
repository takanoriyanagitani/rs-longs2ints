//! # Longs To Ints Converter
//!
//! ## Input
//!
//! Longs(be or le)
//!
//! ## Output
//!
//! Ints(be or le)
//!
//! ## Converter
//!
//! - User defined
//! - Bounded
//!   - less    than i32::MIN -> i32::MIN
//!   - greater than i32::MAX -> i32::MAX
//! - Rejected: out of range -> error

use std::io;

use io::Read;

use io::BufWriter;
use io::Write;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Le,
    Be,
}

impl Mode {
    pub fn to_qword2long(&self) -> impl Fn([u8; 8]) -> i64 {
        match self {
            Self::Le => i64::from_le_bytes,
            Self::Be => i64::from_be_bytes,
        }
    }

    pub fn to_int2dword(&self) -> impl Fn(i32) -> [u8; 4] {
        match self {
            Self::Le => |i: i32| i.to_le_bytes(),
            Self::Be => |i: i32| i.to_be_bytes(),
        }
    }

    pub fn qword2dword<C>(
        i: &Self,
        o: &Self,
        lng2int: C,
    ) -> impl Fn([u8; 8]) -> Result<[u8; 4], io::Error>
    where
        C: Fn(i64) -> Result<i32, io::Error>,
    {
        let q2l = i.to_qword2long();
        let i2d = o.to_int2dword();
        move |q: [u8; 8]| {
            let l: i64 = q2l(q);
            let i: i32 = lng2int(l)?;
            Ok(i2d(i))
        }
    }
}

pub struct ConverterBuilder<C> {
    pub mode_i: Mode,
    pub mode_o: Mode,
    pub long2int: C,
}

impl<C> ConverterBuilder<C>
where
    C: Fn(i64) -> Result<i32, io::Error>,
{
    pub fn to_converter(&self) -> impl Fn([u8; 8]) -> Result<[u8; 4], io::Error> {
        Mode::qword2dword(&self.mode_i, &self.mode_o, &self.long2int)
    }
}

impl<C> ConverterBuilder<C>
where
    C: Fn(i64) -> Result<i32, io::Error>,
{
    pub fn qwords2dwords2consumer<I, O>(&self, qwords: I, consumer: O) -> Result<(), io::Error>
    where
        I: Iterator<Item = Result<[u8; 8], io::Error>>,
        O: FnMut([u8; 4]) -> Result<(), io::Error>,
    {
        let conv = self.to_converter();
        Converter {
            qword_source: qwords,
            qword2dword: conv,
            dword_dest: consumer,
        }
        .qwords2dwords2consumer()
    }
}

#[derive(Clone, Copy)]
pub struct Saturate {
    pub max: i32,
    pub min: i32,
}

impl Saturate {
    pub fn to_converter(&self) -> impl Fn(i64) -> Result<i32, io::Error> {
        |l: i64| {
            let ri: Result<i32, _> = l.try_into();

            let lmax: i64 = self.max.into();
            let lmin: i64 = self.min.into();

            let too_hi: bool = lmax < l;
            let too_lo: bool = l < lmin;

            let oalt: Option<i32> = match (too_hi, too_lo) {
                (false, false) => None,
                (true, true) => None,
                (false, true) => Some(self.min),
                (true, false) => Some(self.max),
            };

            let Ok(i) = ri else {
                return oalt.ok_or_else(|| io::Error::other("unable to convert"));
            };

            Ok(i)
        }
    }
}

impl Default for Saturate {
    fn default() -> Self {
        Self {
            min: i32::MIN,
            max: i32::MAX,
        }
    }
}

#[derive(Default)]
pub struct Reject {}

impl Reject {
    pub fn to_converter(&self) -> impl Fn(i64) -> Result<i32, io::Error> {
        |l: i64| {
            let ri: Result<i32, _> = l.try_into();
            ri.map_err(|e| format!("unable to convert {l}: {e}"))
                .map_err(io::Error::other)
        }
    }
}

pub enum DefaultConvertMode {
    Bounded(Saturate),
    Reject,
}

impl DefaultConvertMode {
    pub fn qwords2dwords2consumer<I, O>(
        &self,
        qwords: I,
        consumer: O,
        mode_i: Mode,
        mode_o: Mode,
    ) -> Result<(), io::Error>
    where
        I: Iterator<Item = Result<[u8; 8], io::Error>>,
        O: FnMut([u8; 4]) -> Result<(), io::Error>,
    {
        match self {
            Self::Reject => ConverterBuilder {
                mode_i,
                mode_o,
                long2int: Reject {}.to_converter(),
            }
            .qwords2dwords2consumer(qwords, consumer),
            Self::Bounded(sat) => ConverterBuilder {
                mode_i,
                mode_o,
                long2int: sat.to_converter(),
            }
            .qwords2dwords2consumer(qwords, consumer),
        }
    }
}

impl DefaultConvertMode {
    pub fn rdr2qwords2ints2dwords2wtr<R, W>(
        &self,
        rdr: R,
        mut wtr: W,
        mode_i: Mode,
        mode_o: Mode,
    ) -> Result<(), io::Error>
    where
        R: Read,
        W: Write,
    {
        let qwords = LongReader { reader: rdr }.into_qwords();
        let dwords_consumer = IntWriter { writer: &mut wtr }.into_dword_consumer();
        self.qwords2dwords2consumer(qwords, dwords_consumer, mode_i, mode_o)?;
        wtr.flush()
    }
}

impl DefaultConvertMode {
    pub fn stdin2qwords2ints2dwords2stdout(
        &self,
        mode_i: Mode,
        mode_o: Mode,
    ) -> Result<(), io::Error> {
        let i = io::stdin().lock();
        let o = io::stdout();
        let mut ol = o.lock();
        self.rdr2qwords2ints2dwords2wtr(i, BufWriter::new(&mut ol), mode_i, mode_o)?;
        ol.flush()
    }
}

pub struct LongReader<R> {
    pub reader: R,
}

impl<R> LongReader<R>
where
    R: Read,
{
    pub fn into_qwords(mut self) -> impl Iterator<Item = Result<[u8; 8], io::Error>> {
        let mut buf: [u8; 8] = [0; 8];
        std::iter::from_fn(move || match self.reader.read_exact(&mut buf) {
            Ok(_) => Some(Ok(buf)),
            Err(e) => match e.kind() {
                io::ErrorKind::UnexpectedEof => None,
                _ => Some(Err(e)),
            },
        })
    }
}

pub struct IntWriter<W> {
    pub writer: W,
}

impl<W> IntWriter<W>
where
    W: Write,
{
    pub fn into_dword_consumer(mut self) -> impl FnMut([u8; 4]) -> Result<(), io::Error> {
        move |d| self.writer.write_all(&d)
    }
}

pub struct Converter<I, C, O> {
    pub qword_source: I,
    pub qword2dword: C,
    pub dword_dest: O,
}

impl<I, C, O> Converter<I, C, O>
where
    I: Iterator<Item = Result<[u8; 8], io::Error>>,
    C: Fn([u8; 8]) -> Result<[u8; 4], io::Error>,
    O: FnMut([u8; 4]) -> Result<(), io::Error>,
{
    pub fn qwords2dwords2consumer(mut self) -> Result<(), io::Error> {
        for rq in self.qword_source {
            let q: [u8; 8] = rq?;
            let converted: [u8; 4] = (self.qword2dword)(q)?;
            (self.dword_dest)(converted)?;
        }
        Ok(())
    }
}
