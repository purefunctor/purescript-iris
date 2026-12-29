module Main where

import Prelude

import Data.Function.Uncurried (Fn2, runFn2)
import Effect (Effect)

class Step a where
  step :: a -> a
  combine :: Fn2 a a a
  finish :: Effect a

repeatStep :: forall a. Step a => Int -> a -> a
repeatStep count start = go count start
  where
  go n value
    | n <= 0 = value
    | otherwise = go (n - 1) (step value)

reduce :: forall a. Step a => Int -> a -> Effect a
reduce n value =
  if n <= 0 then finish
  else do
    next <- finish
    reduce (n - 1) (runFn2 combine value next)

sumCopies :: forall a. Semiring a => Int -> a -> a -> a
sumCopies count amount start = go count start
  where
  go n value = if n <= 0 then value else go (n - 1) (value + amount)

sumInts :: Int -> Int -> Int -> Int
sumInts count amount start = sumCopies count amount start
