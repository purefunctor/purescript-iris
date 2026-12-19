module Main where

import Prelude

updated :: (Int -> Int) -> { value :: Int } -> Int
updated mark record = mark 0 - (mark 1 + (record { value = mark 2 }).value)

withCase :: (Int -> Int) -> Int
withCase mark =
  mark 0 - ((mark 1 + (case mark 2 of
    0 -> 10
    n -> n)) + mark 3)

beforeOr :: (Int -> Boolean) -> { value :: Boolean } -> Boolean
beforeOr match record = match 0 == (match 1 || (record { value = match 2 }).value)

subtractSum :: (Int -> Int) -> Int
subtractSum mark =
  mark 0 -
    ( mark 1 + mark 2 + mark 3 + mark 4 + mark 5 + mark 6 + mark 7
    + mark 8 + mark 9 + mark 10 + mark 11 + mark 12 + mark 13 + mark 14
    + mark 15 + mark 16 + mark 17 + mark 18 + mark 19 + mark 20 + mark 21
    + mark 22 + mark 23 + mark 24 + mark 25 + mark 26 + mark 27 + mark 28
    + mark 29 + mark 30 + mark 31 + mark 32 + mark 33 + mark 34
    )

allMatch :: (Int -> Boolean) -> Boolean
allMatch match =
  match 0 && match 1 && match 2 && match 3 && match 4 && match 5 &&
  match 6 && match 7 && match 8 && match 9 && match 10 && match 11 &&
  match 12 && match 13 && match 14 && match 15 && match 16 && match 17 &&
  match 18 && match 19 && match 20 && match 21 && match 22 && match 23 &&
  match 24 && match 25 && match 26 && match 27 && match 28 && match 29 &&
  match 30 && match 31 && match 32 && match 33 && match 34 && match 35

anyMatch :: (Int -> Boolean) -> Boolean
anyMatch match =
  match 0 || match 1 || match 2 || match 3 || match 4 || match 5 ||
  match 6 || match 7 || match 8 || match 9 || match 10 || match 11 ||
  match 12 || match 13 || match 14 || match 15 || match 16 || match 17 ||
  match 18 || match 19 || match 20 || match 21 || match 22 || match 23 ||
  match 24 || match 25 || match 26 || match 27 || match 28 || match 29 ||
  match 30 || match 31 || match 32 || match 33 || match 34 ||
  case match 35 of
    true -> true
    false -> false
