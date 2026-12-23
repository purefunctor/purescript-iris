module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (catchException, message)
import Effect.Ref as Ref
import Partial.Unsafe (unsafeCrashWith)

checked :: Int -> Int
checked 0 = 1 + unsafeCrashWith "zero"
checked n = n + 1

letter :: Int -> Char
letter n = if checked n > 0 then 'β' else 'a'

run :: Int -> Effect Unit
run input = catchException (log <<< message) do
  cell <- Ref.new input
  n <- Ref.read cell
  let label = "value " <> show n
  log (label <> show (letter n))

main :: Effect Unit
main = do
  run 0
  run 2
