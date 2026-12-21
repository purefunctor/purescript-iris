#include "iris.h"

iris_value Data_Function_Uncurried__mkFn0(iris_object *function) {
  iris_dup_object(function);
  return iris_call_1(iris_from_object(function), IRIS_UNIT);
}

iris_value Data_Function_Uncurried__mkFn2(iris_object *function, iris_value argument1, iris_value argument2) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  return result;
}

iris_value Data_Function_Uncurried__mkFn3(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  return result;
}

iris_value Data_Function_Uncurried__mkFn4(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  return result;
}

iris_value Data_Function_Uncurried__mkFn5(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  return result;
}

iris_value Data_Function_Uncurried__mkFn6(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  return result;
}

iris_value Data_Function_Uncurried__mkFn7(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  return result;
}

iris_value Data_Function_Uncurried__mkFn8(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7, iris_value argument8) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  result = iris_call_1(result, iris_dup(argument8));
  return result;
}

iris_value Data_Function_Uncurried__mkFn9(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7, iris_value argument8, iris_value argument9) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  result = iris_call_1(result, iris_dup(argument8));
  result = iris_call_1(result, iris_dup(argument9));
  return result;
}

iris_value Data_Function_Uncurried__mkFn10(iris_object *function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7, iris_value argument8, iris_value argument9, iris_value argument10) {
  iris_dup_object(function);
  iris_value result = iris_from_object(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  result = iris_call_1(result, iris_dup(argument8));
  result = iris_call_1(result, iris_dup(argument9));
  result = iris_call_1(result, iris_dup(argument10));
  return result;
}

iris_value Data_Function_Uncurried__runFn2(iris_value function, iris_value argument1, iris_value argument2) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  return result;
}

iris_value Data_Function_Uncurried__runFn3(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  return result;
}

iris_value Data_Function_Uncurried__runFn4(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  return result;
}

iris_value Data_Function_Uncurried__runFn5(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  return result;
}

iris_value Data_Function_Uncurried__runFn6(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  return result;
}

iris_value Data_Function_Uncurried__runFn7(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  return result;
}

iris_value Data_Function_Uncurried__runFn8(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7, iris_value argument8) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  result = iris_call_1(result, iris_dup(argument8));
  return result;
}

iris_value Data_Function_Uncurried__runFn9(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7, iris_value argument8, iris_value argument9) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  result = iris_call_1(result, iris_dup(argument8));
  result = iris_call_1(result, iris_dup(argument9));
  return result;
}

iris_value Data_Function_Uncurried__runFn10(iris_value function, iris_value argument1, iris_value argument2, iris_value argument3, iris_value argument4, iris_value argument5, iris_value argument6, iris_value argument7, iris_value argument8, iris_value argument9, iris_value argument10) {
  iris_value result = iris_dup(function);
  result = iris_call_1(result, iris_dup(argument1));
  result = iris_call_1(result, iris_dup(argument2));
  result = iris_call_1(result, iris_dup(argument3));
  result = iris_call_1(result, iris_dup(argument4));
  result = iris_call_1(result, iris_dup(argument5));
  result = iris_call_1(result, iris_dup(argument6));
  result = iris_call_1(result, iris_dup(argument7));
  result = iris_call_1(result, iris_dup(argument8));
  result = iris_call_1(result, iris_dup(argument9));
  result = iris_call_1(result, iris_dup(argument10));
  return result;
}
