#include "iris.h"

#include <math.h>

int32_t Data_Bounded__topInt(void) { return INT32_MAX; }

int32_t Data_Bounded__bottomInt(void) { return INT32_MIN; }

uint32_t Data_Bounded__topChar(void) { return 0xFFFF; }

uint32_t Data_Bounded__bottomChar(void) { return 0; }

double Data_Bounded__topNumber(void) { return INFINITY; }

double Data_Bounded__bottomNumber(void) { return -INFINITY; }
