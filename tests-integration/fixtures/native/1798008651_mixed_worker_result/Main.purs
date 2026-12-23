module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Ref as Ref
import Effect.Unsafe (unsafePerformEffect)
import Unsafe.Coerce (unsafeCoerce)

choose :: Int -> Ref.Ref Int -> Int
choose 0 cell = unsafePerformEffect (Ref.read cell)
choose 1 _ = 23
choose n cell = choose (n - 2) cell

mixed :: Int -> Boolean -> Int
mixed 0 flag = unsafeCoerce flag
mixed 1 _ = 65
mixed n flag = mixed (n - 2) flag

main :: Effect Unit
main = do
  cell <- Ref.new 41
  log (show (choose 4 cell))
  log (show (choose 5 cell))
  log (show (mixed 5 true))
