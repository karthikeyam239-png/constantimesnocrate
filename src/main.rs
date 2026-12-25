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

/// Constant-time equality check for two single bytes.
/// Returns 'Choice(0xFF)' if 'a == b', and 'Choice(0x00)' otherwise.
#[inline(always)]
pub fn ct_eq_u8(a: u8,b: u8) -> Choice {
	// XOR will give 0 if and only if all bits matched .
	let diff = a ^b;
	// now we will collapse 8 bits of diff into msb 
	// if diff = 0 , both diff and -diff have msb = 0.
	// if diff !=0 .either one will have msb =1 .
	let is_non_zero = (diff | diff.wrapping_neg()) >> 7;
	// now adding invert 1 so it will result the true or fasle
	let is_equal = is_non_zero ^ 1;
		
	// now crate a choice from this is_queal value
	Choice::from_bit(is_equal)
}
/// Constant -time comparison of two single byte slices
/// this will always processes every byte regardless of where a mismatch occurs.
pub fn ct_eq_slices(a : &[u8],b : &[u8]) -> Choice {
	if a.len() != b.len() {
		return Choice::from_bit(0);
	}
	let mut accumulator: u8 = 0;
	
	// Bitwise or accumulates any differing bits without early exit 
	for i in 0..a.len() {
		accumulator |= a[i] ^ b[i];
	}
	ct_eq_u8(accumulator,0)
}
/// now this is
/// Constant-time conditional selection for a single byte.
/// Retursn 'a' if 'choice' is True ('0xFF'), or 'b' if Flase ('0x00').
#[inline(always)]
pub fn ct_select_u8(a : u8,b : u8,choice: Choice) -> u8 {
	let mask = choice.unwrap_mask();
	// Standard branchless mulitplexer::
	// if mask == 0xFF: b ^ (0Xff & (a ^ b)) =  b ^ a ^ b = a
	// if mask == 0x00: b ^ (0x00 & (a ^b)) =  b ^ 0 = b 
	b ^ (mask & (a ^ b))
}
/// this is Constant time conditional selection for 'u64' words useful for big integer 
pub fn ct_select_u64(a: u64,b : u64,choice: Choice) -> u64 {
	// now will extend the 8-bit mask into a 64 bit mask (0xF....F).
	let mask = (choice.unwrap_mask() as i8) as i64 as u64;
	b ^ (mask & (a ^ b))
}
/// this is Constant-tiem conditional swap of two equal-length byte buffers in place
/// this will swap 'a' and 'b' if  choice is ture('0xFF');we will leave them unchanged if false(0x00).
pub fn ct_swap_slices(a : &mut [u8],b : &mut [u8],choice:Choice) {
	assert_eq!(a.len(),b.len(),"Buffers must have identical lengths");
	let mask = choice.unwrap_mask();
	for i in 0..a.len() {
		let diff = mask & (a[i] ^ b[i]);
		a[i] ^= diff;
		b[i] ^= diff;
	}
}
/// Constant-time conditional copy into dst from src
/// overwriters dst with src if choice is true(0xff).if not keeps unchanged 
pub fn ct_assign_slices(dst: &mut [u8],src : &[u8],choice:Choice) {
	assert_eq!(dst.len(),src.len(),"buffers should be same legnth");
	let mask = choice.unwrap_mask();
	for i in 0..dst.len() {
		dst[i] = dst[i] ^ (mask & (dst[i] ^ src[i]));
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
	
	let is_valid = ct_eq_slices(&expected_tag,&valid_tag);
	let is_forged = ct_eq_slices(&expected_tag,&forged_tag);
	println!("Valid tag match: {}",is_valid.into_bool());
	println!("Forged tag match: {}",is_forged.into_bool());
	
	// now  this will be a demostraoin
	// we will select a fallback key on authentication failure without branching on whether decryption succeeded.
	let real_session_key = [0xAAu8;16];
	let dummy_reject_key = [0x00u8;16];
	
	let mut active_key = dummy_reject_key;
	ct_assign_slices(&mut active_key,&real_session_key,is_valid);
	println!("Selected key (valid): {:02x?}",&active_key[..4]);
	ct_assign_slices(&mut active_key,&real_session_key,is_forged);
	println!("Selected key (forged): {:02X?}",&active_key[..4]);
	// now this another demonstratoin 
	// this is conditional swap (used in montgomery ladder
	let mut reg_x2 = [0x11u8;8];
	let mut reg_x3 = [0x22u8;8];
	let secret_scalar_bit = Choice::from_bit(1);
	// now conditonal swap 
	ct_swap_slices(&mut reg_x2,&mut reg_x3,secret_scalar_bit);
	println!("Swapped reg_x2: {:02x?},reg_x3: {:02x?}",&reg_x2[..4],&reg_x3[..4]);
		
	
}


			
