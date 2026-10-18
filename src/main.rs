use core::ptr;

/// now we will implement a 
/// a constant time choice represented as a bitmask.
/// '0x00' as False ,'0xFF' for True.
#[derive(Copy,Clone,Debug)]
#[repr(transparent)]
// creating a choice struct for better orgainzing
pub struct Choice(u8);
// now implementing Choie struct 
impl Choice {
	/// this fn will create a 'choice ' from a bit that must be either '0' or '1' .
	#[inline(always)]
	pub fn from_bit(bit: u8) -> Self {
		// debug assertion
		debug_assert!(bit == 0 || bit == 1);
		// if bit == 1: 0u8.wrapping_sub(1) -> 0xFF (1111_1111)
		// if bit == 0 : 0u8.wrapping_sub(0) -> 0x00 (0000_0000)
		let mask = 0u8.wrapping_sub(bit);
		Self(Self::black_box(mask))
	}
	/// Returns the raw '0x00' or '0xFF' mask.
	#[inline(always)]
	pub fn unwrap_mask(self) -> u8 {
		self.0
	}

	/// Converts the 'Choice' into a standard 'bool' Only at the final boundary 
	/// i mean when returning an authentication pass/fail resutl to the caller.
	#[inline(always)]
	pub fn into_bool(self) -> bool {
		self.0 == 0xFF
	}
	
	// optmization barrier,this will forces the compiler to treat the value as opaque.
	///so LLVM cannot convert bitwise masks back into 'if/else' jump instructions.
	#[inline(always)]
	fn black_box(val : u8) -> u8 {
		unsafe {
			ptr::read_volatile(&val)
		}
	}
}
	

fn main(){
	// this is a demonstrratin on this concept
	let expected_tag: [u8;32] = [
		0x9f,0x86,0xd0,0x81,0x88,0x4c,0x7d,0x65,
		0x9a,0x2f,0xea,0xa0,0xc5,0x5a,0xd0,0x15,
		0xa3,0xbf,0x4f,0x1b,0x2b,0x0b,0x82,0x2c,
		0xd1,0x5d,0x6c,0x15,0xb0,0xf0,0x0a,0x08,
	];
	let valid_tag = expected_tag;
	let mut forged_tag = expected_tag;
	forged_tag[0] ^= 0x02;
	println!("valid tag: {:02x?}",&valid_tag);
	println!("forged tag: {:02x?}",&forged_tag);
	
		
	
}


			
