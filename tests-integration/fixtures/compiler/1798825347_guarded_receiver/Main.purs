module Main where

import Prelude

import Data.Maybe (Maybe(..))

type Row = { run :: Int -> Int, other :: Int -> Int }

literal :: Row -> Int
literal row = (case row of target | true -> target.run) 7

substituted :: Row -> Int
substituted row =
  (\b -> (case row of
    target | b -> target.run
    _ -> row.other) 7) true

scrutinee :: Row -> Int
scrutinee row =
  (\b -> (case b of
    true -> row.run
    false -> row.other) 7) true

fallback :: Row -> Int
fallback row = (if false then row.other else row.run) 7

folded :: Row -> Int
folded row =
  (case row of
    target | not false -> target.run
    _ -> row.other) 7

selected :: Row -> Int
selected row =
  (\b -> (case Just row of
    Just target | b -> target.run
    _ -> row.other) 7) true

later :: Row -> Int
later row =
  (\b c -> (case Just row of
    Just target | b -> target.run
    Just target | c -> target.other
    _ -> row.run) 7) false true

matched :: Row -> Int
matched row =
  (case 1 of
    1 -> row.run
    _ -> row.other) 7

nested :: Boolean -> Row -> Int
nested b row =
  let run = row.run
  in case { inner: { call: run } } of
    { inner: target } | b -> target.call 7
    _ -> run 7
