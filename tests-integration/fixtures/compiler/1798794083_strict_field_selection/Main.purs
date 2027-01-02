module Main where

import Prelude

import Data.Tuple (Tuple(..), fst)

view :: { value :: Int } -> Int
view input = fst (Tuple input.value (\value -> input { value = value }))

first :: (Int -> Int) -> Int
first read = fst (Tuple (read 5) (read 9))

partial :: (Int -> Int) -> Int -> Int
partial read = (\(Tuple a _) b -> a + b) (Tuple (read 1) (read 6))

combine :: (Int -> Int) -> Int
combine read =
  let
    pair = { left: read 2, right: read 8 }
    right = pair.right
    left = pair.left
  in right - left + right

select :: (Int -> Int) -> { value :: Int, config :: { limit :: Int } }
select read =
  let row = { value: read 7, config: { limit: 4 } }
  in if row.config.limit + 1 == 5 then row else row { value = read 0 }

invoke :: (Int -> Int -> Int) -> Int
invoke make =
  let pair = { run: make 2, bias: 4 }
  in pair.run 3

capture :: (Int -> Int) -> Int -> Int
capture read = case read 7 of
  x -> \n -> x + n + x

discarded :: (Int -> Int) -> Int
discarded read = case read 9 of
  unused -> 0

detached :: (Int -> { run :: Int -> Int }) -> Int
detached make = (case make 2 of pair -> pair.run) 3

relayed :: { run :: Int -> Int, bias :: Int } -> Int
relayed row = (let Tuple target _ = Tuple row row.bias in target.run) 7

aliased :: { run :: Int -> Int, bias :: Int } -> Int
aliased row = (let Tuple target _ = Tuple row 0 in let f = target.run in f) 7

direct :: { run :: Int -> Int, bias :: Int } -> Int
direct row = let Tuple target _ = Tuple row row.bias in target.run 7

data Result = Found Int | Missing

choose :: (Int -> Int) -> Result
choose read =
  let
    source = { result: Found (read 3) }
    checked = { source, audit: read 5 }
  in case checked.source.result of
    result@(Found _) -> result
    Missing -> Found (read 7)

share :: (Int -> Int) -> { first :: Result, second :: Result }
share read =
  let result = Found (read 9)
  in { first: result, second: result }
