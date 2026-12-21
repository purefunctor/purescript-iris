#include "iris.h"

#include <math.h>

#define IRIS_MILLISECONDS_PER_DAY 86400000.0

typedef struct iris_date_time {
  int32_t year;
  int32_t month;
  int32_t day;
  int32_t hour;
  int32_t minute;
  int32_t second;
  int32_t millisecond;
  int32_t weekday;
} iris_date_time;

typedef struct iris_civil {
  int64_t year;
  int32_t month;
  int32_t day;
} iris_civil;

static int64_t floor_divide(int64_t numerator, int64_t denominator) {
  int64_t quotient = numerator / denominator;
  if ((numerator % denominator != 0) && ((numerator < 0) != (denominator < 0))) {
    quotient--;
  }
  return quotient;
}

static int64_t days_from_civil(int64_t year, int64_t month, int64_t day) {
  year += floor_divide(month, 12);
  month -= floor_divide(month, 12) * 12;
  int64_t shifted_year = month < 2 ? year - 1 : year;
  int64_t era = floor_divide(shifted_year, 400);
  int64_t year_of_era = shifted_year - era * 400;
  int64_t shifted_month = month < 2 ? month + 10 : month - 2;
  int64_t day_of_year = (153 * shifted_month + 2) / 5;
  int64_t day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
  return era * 146097 + day_of_era - 719468 + day - 1;
}

static iris_civil civil_from_days(int64_t days) {
  days += 719468;
  int64_t era = floor_divide(days, 146097);
  int64_t day_of_era = days - era * 146097;
  int64_t year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
  int64_t day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
  int64_t shifted_month = (5 * day_of_year + 2) / 153;
  int32_t day = (int32_t)(day_of_year - (153 * shifted_month + 2) / 5 + 1);
  int32_t month = (int32_t)(shifted_month < 10 ? shifted_month + 3 : shifted_month - 9);
  int64_t year = year_of_era + era * 400 + (month <= 2 ? 1 : 0);
  return (iris_civil){year, month, day};
}

static double time_clip(double time) {
  if (isnan(time) || fabs(time) > 8.64e15) {
    return NAN;
  }
  return trunc(time) + 0.0;
}

static double make_time(int64_t year, int64_t month, int64_t day, double time_of_day) {
  return (double)days_from_civil(year, month, day) * IRIS_MILLISECONDS_PER_DAY + time_of_day;
}

static double date_utc(int32_t year, int32_t month, int32_t day, int32_t hour, int32_t minute, int32_t second,
                       int32_t millisecond) {
  double time_of_day = (double)hour * 3600000.0 + (double)minute * 60000.0 + (double)second * 1000.0 + millisecond;
  if (year < 0 || year > 99) {
    return time_clip(make_time(year, month, day, time_of_day));
  }

  double time = time_clip(make_time(1900 + (int64_t)year, month, day, time_of_day));
  if (isnan(time)) {
    return time;
  }

  double days = floor(time / IRIS_MILLISECONDS_PER_DAY);
  iris_civil civil = civil_from_days((int64_t)days);
  double within_day = time - days * IRIS_MILLISECONDS_PER_DAY;
  return time_clip(make_time(year, civil.month - 1, civil.day, within_day));
}

static iris_date_time date_split(double time) {
  time = trunc(time);
  double days = floor(time / IRIS_MILLISECONDS_PER_DAY);
  iris_civil civil = civil_from_days((int64_t)days);
  int64_t within_day = (int64_t)(time - days * IRIS_MILLISECONDS_PER_DAY);
  int64_t weekday = (int64_t)days + 4;
  return (iris_date_time){
      .year = (int32_t)civil.year,
      .month = civil.month,
      .day = civil.day,
      .hour = (int32_t)(within_day / 3600000),
      .minute = (int32_t)(within_day / 60000 % 60),
      .second = (int32_t)(within_day / 1000 % 60),
      .millisecond = (int32_t)(within_day % 1000),
      .weekday = (int32_t)(weekday - floor_divide(weekday, 7) * 7),
  };
}

iris_value Data_Date__canonicalDateImpl(iris_object *constructor, int32_t year, int32_t month, int32_t day) {
  iris_date_time date = date_split(date_utc(year, month - 1, day, 0, 0, 0, 0));
  iris_dup_object(constructor);
  iris_value result = iris_call_1(iris_from_object(constructor), iris_from_int(date.year));
  result = iris_call_1(result, iris_from_int(date.month));
  return iris_call_1(result, iris_from_int(date.day));
}

int32_t Data_Date__calcWeekday(int32_t year, int32_t month, int32_t day) {
  return date_split(date_utc(year, month - 1, day, 0, 0, 0, 0)).weekday;
}

double Data_Date__calcDiff(int32_t first_year, int32_t first_month, int32_t first_day, int32_t second_year,
                           int32_t second_month, int32_t second_day) {
  double first = date_utc(first_year, first_month - 1, first_day, 0, 0, 0, 0);
  double second = date_utc(second_year, second_month - 1, second_day, 0, 0, 0, 0);
  return first - second;
}

static iris_record *date_time_record(iris_date_time date) {
  static iris_record_layout layout;
  static const char *const names[] = {"year", "month", "day", "hour", "minute", "second", "millisecond"};
  iris_value values[] = {iris_from_int(date.year),   iris_from_int(date.month),  iris_from_int(date.day),
                         iris_from_int(date.hour),   iris_from_int(date.minute), iris_from_int(date.second),
                         iris_from_int(date.millisecond)};
  return iris_record_build(&layout, 7, names, values);
}

static double record_utc(iris_record *record) {
  static uint32_t labels[7] = {UINT32_MAX};
  static const char *const names[] = {"year", "month", "day", "hour", "minute", "second", "millisecond"};
  if (labels[0] == UINT32_MAX) {
    for (uint32_t index = 0; index < 7; index++) {
      labels[index] = iris_label(names[index]);
    }
  }

  int32_t fields[7];
  for (uint32_t index = 0; index < 7; index++) {
    fields[index] = iris_to_int(iris_record_get(record, labels[index]));
  }
  return date_utc(fields[0], fields[1] - 1, fields[2], fields[3], fields[4], fields[5], fields[6]);
}

double Data_DateTime__calcDiff(iris_record *first, iris_record *second) {
  return record_utc(first) - record_utc(second);
}

iris_object *Data_DateTime__adjustImpl(iris_object *just, iris_object *nothing, double offset, iris_record *record) {
  double time = time_clip(record_utc(record) + offset);
  if (isnan(time)) {
    iris_dup_object(nothing);
    return nothing;
  }

  iris_record *adjusted = date_time_record(date_split(time));
  iris_dup_object(just);
  return iris_as_object(iris_call_1(iris_from_object(just), iris_from_object(&adjusted->header)));
}

double Data_DateTime_Instant__fromDateTimeImpl(int32_t year, int32_t month, int32_t day, int32_t hour, int32_t minute,
                                               int32_t second, int32_t millisecond) {
  return date_utc(year, month - 1, day, hour, minute, second, millisecond);
}

iris_value Data_DateTime_Instant__toDateTimeImpl(iris_object *constructor, double instant) {
  iris_date_time date = date_split(instant);
  int32_t fields[] = {date.year, date.month, date.day, date.hour, date.minute, date.second, date.millisecond};
  iris_dup_object(constructor);
  iris_value result = iris_from_object(constructor);
  for (uint32_t index = 0; index < 7; index++) {
    result = iris_call_1(result, iris_from_int(fields[index]));
  }
  return result;
}
