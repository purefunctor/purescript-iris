#include "iris.h"

int32_t Data_Int_Bits__and(int32_t left, int32_t right) { return left & right; }

int32_t Data_Int_Bits__or(int32_t left, int32_t right) { return left | right; }

int32_t Data_Int_Bits__xor(int32_t left, int32_t right) { return left ^ right; }

int32_t Data_Int_Bits__shl(int32_t value, int32_t shift) { return (int32_t)((uint32_t)value << (shift & 31)); }

int32_t Data_Int_Bits__shr(int32_t value, int32_t shift) { return value >> (shift & 31); }

int32_t Data_Int_Bits__zshr(int32_t value, int32_t shift) { return (int32_t)((uint32_t)value >> (shift & 31)); }

int32_t Data_Int_Bits__complement(int32_t value) { return ~value; }
