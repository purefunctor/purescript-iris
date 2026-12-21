#include "iris.h"

int32_t Data_Enum__toCharCode(uint32_t character) { return (int32_t)character; }

uint32_t Data_Enum__fromCharCode(int32_t code) { return (uint32_t)code & 0xFFFF; }
