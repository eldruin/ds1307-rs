use crate::{BitFlags, Ds1307, Error, Register};
#[cfg(feature = "blocking")]
use embedded_hal::i2c::I2c;
#[cfg(feature = "async")]
use embedded_hal_async::i2c::I2c as AsyncI2c;

#[cfg(feature = "blocking")]
impl<I2C, E> Ds1307<I2C>
where
    I2C: I2c<Error = E>,
{
    /// Read if the clock is running.
    pub fn running(&mut self) -> Result<bool, Error<E>> {
        Ok(!self.register_bit_flag_high(Register::SECONDS, BitFlags::CH)?)
    }

    /// Set the clock to run (default on power-on).
    /// (Does not alter the device register if already running).
    pub fn set_running(&mut self) -> Result<(), Error<E>> {
        // Clock Halt (CH) bit should be cleared for oscillator to work.
        self.clear_register_bit_flag(Register::SECONDS, BitFlags::CH)
    }

    /// Halt the clock.
    /// (Does not alter the device register if already halted).
    pub fn halt(&mut self) -> Result<(), Error<E>> {
        // Clock Halt (CH) bit should be set for oscillator to stop.
        self.set_register_bit_flag(Register::SECONDS, BitFlags::CH)
    }
}

#[cfg(feature = "async")]
impl<I2C, E> Ds1307<I2C>
where
    I2C: AsyncI2c<Error = E>,
{
    /// Read if the clock is running asynchronously.
    pub async fn running_async(&mut self) -> Result<bool, Error<E>> {
        Ok(!self
            .register_bit_flag_high_async(Register::SECONDS, BitFlags::CH)
            .await?)
    }

    /// Set the clock to run (default on power-on) asynchronously.
    /// (Does not alter the device register if already running).
    pub async fn set_running_async(&mut self) -> Result<(), Error<E>> {
        // Clock Halt (CH) bit should be cleared for oscillator to work.
        self.clear_register_bit_flag_async(Register::SECONDS, BitFlags::CH)
            .await
    }

    /// Halt the clock asynchronously.
    /// (Does not alter the device register if already halted).
    pub async fn halt_async(&mut self) -> Result<(), Error<E>> {
        // Clock Halt (CH) bit should be set for oscillator to stop.
        self.set_register_bit_flag_async(Register::SECONDS, BitFlags::CH)
            .await
    }
}
