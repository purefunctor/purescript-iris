module Main where

import Prelude

import Data.Maybe (Maybe, maybe)
import Stream (Steps, count, countCase, countWhile, countWith, twice)

advance :: (Int -> Maybe Int) -> Int -> Int
advance next limit = count \i done yield ->
  if i >= limit then done unit
  else yield (maybe (i + 1) (\step -> step + i) (next i))

doubleStep :: { step :: Int -> Int } -> Int -> Int
doubleStep input limit = count \i done yield ->
  if i >= limit then done unit else yield (twice input.step i)

shared :: (Int -> Boolean) -> Int -> Int
shared test limit = countWhile { test } \i done yield ->
  if i >= limit then done unit else yield (i + 1)

fresh :: (Int -> Boolean) -> Int -> Int
fresh test limit = count \i done yield ->
  let ops = { test, limit }
  in if i < limit && ops.test i then yield (i + 1) else done unit

guarded :: (Int -> Boolean) -> Int -> Int
guarded test limit = count \i done yield ->
  case { test } of
    ops | i < limit -> if ops.test i then yield (i + 1) else done unit
    _ -> done unit

fast :: Steps -> Int -> Int
fast ops limit = countWith true ops \i done yield ->
  if i >= limit then done unit else yield i

slow :: Steps -> Int -> Int
slow ops limit = countWith false ops \i done yield ->
  if i >= limit then done unit else yield i

matched :: Steps -> Int -> Int
matched ops limit = countCase true ops \i done yield ->
  if i >= limit then done unit else yield i
