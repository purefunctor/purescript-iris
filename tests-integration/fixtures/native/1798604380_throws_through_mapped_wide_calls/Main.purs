module Main where

import Prelude

import Data.Array as Array
import Data.Either (either)
import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (message, throw, try)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)

wide :: Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int -> Int
wide a b c d e f g h i j
  | a == 0 = if b > 40 then unsafePerformEffect (throw ("wide " <> show (b + c + d + e + f + g + h + i + j))) else b
  | otherwise = wide (a - 1) c d e f g h i j b + wide (a - 1) b d c f e h g j i

narrow :: Int -> Int -> Int
narrow k n = wide 2 n (n * 2) k 3 4 5 6 7 8

other :: Int -> Int -> Int
other k n = wide 1 n k n k 4 5 6 7 8

report :: Int -> Int -> Effect Unit
report limit k = do
  let names = map show (Array.range 0 k)
  outcome <- try do
    bound <- Ref.new limit >>= Ref.read
    let first = map (narrow k) (Array.range 0 bound)
    let second = map (other k) first
    log (show first)
    log (show second)
    pure (show (Array.zipWith (narrow <<< (_ + k)) first second) <> show names)
  log (either message identity outcome <> show names)

main :: Effect Unit
main = do
  report 3 1
  report 10 2
  report 60 3
  report 25 4
