#include "iris.h"

#ifdef FOR_MAIN
int32_t Main__mainName(void) { return 1; }
#endif

#ifdef FOR_OTHER
int32_t Other__otherName(void) { return 2; }
#endif
