module Main where

import Prelude

inlined :: Int -> Int
inlined x =
  let
    record = { value: x, label: "unused" }
  in
    record.value

shared :: Int -> Int
shared x =
  let
    record = { value: x, label: "unused" }
  in
    record.value + record.value

captured :: Int -> Unit -> Int
captured x =
  let
    record = { value: x, label: "unused" }
  in
    \_ -> record.value

nested :: Int -> Int
nested x =
  let
    record = { inner: { value: x, other: 1 }, flag: true }
  in
    record.inner.value
