use crate::{BitFlags, Ds1307, Error, Register};
#[cfg(feature = "blocking")]
use embedded_hal::i2c::I2c;
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c as AsyncI2c;

/// Square-wave output rate
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum SqwOutRate {
    /// 1 Hz
    Hz1,
    /// 4.096 kHz
    Khz4_096,
    /// 8.192 kHz
    Khz8_192,
    /// 32.768 kHz
    #[default]
    Khz32_768,
}

/// Square-wave output level
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum SqwOutLevel {
    /// Low
    Low,
    /// High
    #[default]
    High,
}

#[cfg(feature = "blocking")]
impl<I2C, E> Ds1307<I2C>
where
    I2C: I2c<Error = E>,
{
    /// Read whether the square-wave output is enabled.
    pub fn square_wave_output_enabled(&mut self) -> Result<bool, Error<E>> {
        self.register_bit_flag_high(Register::SQWOUT, BitFlags::SQWE)
    }

    /// Enable the square-wave output.
    /// (Does not alter the device register if already enabled).
    pub fn enable_square_wave_output(&mut self) -> Result<(), Error<E>> {
        self.set_register_bit_flag(Register::SQWOUT, BitFlags::SQWE)
    }

    /// Disable the square-wave output.
    /// (Does not alter the device register if already disabled).
    pub fn disable_square_wave_output(&mut self) -> Result<(), Error<E>> {
        self.clear_register_bit_flag(Register::SQWOUT, BitFlags::SQWE)
    }

    /// Read status of square-wave output level control bit.
    pub fn square_wave_output_level(&mut self) -> Result<SqwOutLevel, Error<E>> {
        if self.register_bit_flag_high(Register::SQWOUT, BitFlags::OUTLEVEL)? {
            Ok(SqwOutLevel::High)
        } else {
            Ok(SqwOutLevel::Low)
        }
    }

    /// Set square-wave output level.
    /// (Does not alter the device register if same level is already configured).
    pub fn set_square_wave_output_level(&mut self, level: SqwOutLevel) -> Result<(), Error<E>> {
        match level {
            SqwOutLevel::Low => self.clear_register_bit_flag(Register::SQWOUT, BitFlags::OUTLEVEL),
            SqwOutLevel::High => self.set_register_bit_flag(Register::SQWOUT, BitFlags::OUTLEVEL),
        }
    }

    /// Read square-wave output rate control bits.
    pub fn square_wave_output_rate(&mut self) -> Result<SqwOutRate, Error<E>> {
        let data = self.read_register(Register::SQWOUT)?;
        let rs1 = (data & BitFlags::OUTRATERS1) != 0;
        let rs0 = (data & BitFlags::OUTRATERS0) != 0;
        match (rs1, rs0) {
            (false, false) => Ok(SqwOutRate::Hz1),
            (false, true) => Ok(SqwOutRate::Khz4_096),
            (true, false) => Ok(SqwOutRate::Khz8_192),
            (true, true) => Ok(SqwOutRate::Khz32_768),
        }
    }

    /// Set square-wave output rate.
    pub fn set_square_wave_output_rate(&mut self, rate: SqwOutRate) -> Result<(), Error<E>> {
        let data = self.read_register(Register::SQWOUT)?;
        let data = data & !BitFlags::OUTRATERS1 & !BitFlags::OUTRATERS0;
        let sqwout = match rate {
            SqwOutRate::Hz1 => data,
            SqwOutRate::Khz4_096 => data | BitFlags::OUTRATERS0,
            SqwOutRate::Khz8_192 => data | BitFlags::OUTRATERS1,
            SqwOutRate::Khz32_768 => data | BitFlags::OUTRATERS1 | BitFlags::OUTRATERS0,
        };
        self.write_register(Register::SQWOUT, sqwout)
    }
}

#[cfg(feature = "async")]
impl<I2C, E> Ds1307<I2C>
where
    I2C: AsyncI2c<Error = E>,
{
    /// Read whether the square-wave output is enabled asynchronously.
    pub async fn square_wave_output_enabled_async(&mut self) -> Result<bool, Error<E>> {
        self.register_bit_flag_high_async(Register::SQWOUT, BitFlags::SQWE)
            .await
    }

    /// Enable the square-wave output asynchronously.
    /// (Does not alter the device register if already enabled).
    pub async fn enable_square_wave_output_async(&mut self) -> Result<(), Error<E>> {
        self.set_register_bit_flag_async(Register::SQWOUT, BitFlags::SQWE)
            .await
    }

    /// Disable the square-wave output asynchronously.
    /// (Does not alter the device register if already disabled).
    pub async fn disable_square_wave_output_async(&mut self) -> Result<(), Error<E>> {
        self.clear_register_bit_flag_async(Register::SQWOUT, BitFlags::SQWE)
            .await
    }

    /// Read status of square-wave output level control bit asynchronously.
    pub async fn square_wave_output_level_async(&mut self) -> Result<SqwOutLevel, Error<E>> {
        if self
            .register_bit_flag_high_async(Register::SQWOUT, BitFlags::OUTLEVEL)
            .await?
        {
            Ok(SqwOutLevel::High)
        } else {
            Ok(SqwOutLevel::Low)
        }
    }

    /// Set square-wave output level asynchronously.
    /// (Does not alter the device register if same level is already configured).
    pub async fn set_square_wave_output_level_async(
        &mut self,
        level: SqwOutLevel,
    ) -> Result<(), Error<E>> {
        match level {
            SqwOutLevel::Low => {
                self.clear_register_bit_flag_async(Register::SQWOUT, BitFlags::OUTLEVEL)
                    .await
            }
            SqwOutLevel::High => {
                self.set_register_bit_flag_async(Register::SQWOUT, BitFlags::OUTLEVEL)
                    .await
            }
        }
    }

    /// Read square-wave output rate control bits asynchronously.
    pub async fn square_wave_output_rate_async(&mut self) -> Result<SqwOutRate, Error<E>> {
        let data = self.read_register_async(Register::SQWOUT).await?;
        let rs1 = (data & BitFlags::OUTRATERS1) != 0;
        let rs0 = (data & BitFlags::OUTRATERS0) != 0;
        match (rs1, rs0) {
            (false, false) => Ok(SqwOutRate::Hz1),
            (false, true) => Ok(SqwOutRate::Khz4_096),
            (true, false) => Ok(SqwOutRate::Khz8_192),
            (true, true) => Ok(SqwOutRate::Khz32_768),
        }
    }

    /// Set square-wave output rate asynchronously.
    pub async fn set_square_wave_output_rate_async(
        &mut self,
        rate: SqwOutRate,
    ) -> Result<(), Error<E>> {
        let data = self.read_register_async(Register::SQWOUT).await?;
        let data = data & !BitFlags::OUTRATERS1 & !BitFlags::OUTRATERS0;
        let sqwout = match rate {
            SqwOutRate::Hz1 => data,
            SqwOutRate::Khz4_096 => data | BitFlags::OUTRATERS0,
            SqwOutRate::Khz8_192 => data | BitFlags::OUTRATERS1,
            SqwOutRate::Khz32_768 => data | BitFlags::OUTRATERS1 | BitFlags::OUTRATERS0,
        };
        self.write_register_async(Register::SQWOUT, sqwout).await
    }
}
