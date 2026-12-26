module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (catchException, message)
import Effect.Ref as Ref
import Partial.Unsafe (unsafeCrashWith)

data List a = Cons a (List a) | Nil

prepend :: Int -> Int -> List Int -> List Int
prepend low high list =
  if high < low then list else prepend low (high - 1) (Cons high list)

label :: Int -> Int -> String
label stop value
  | value == stop = unsafeCrashWith ("stopped at " <> show value)
  | otherwise = show value

labels :: Int -> List Int -> List String
labels _ Nil = Nil
labels stop (Cons head tail) = Cons (label stop head) (labels stop tail)

ordered :: forall a. Eq a => (Int -> a) -> Int -> List a -> Boolean
ordered _ next Nil = next == 3001
ordered expected next (Cons head tail) =
  if head == expected next then ordered expected (next + 1) tail else false

run :: Int -> Effect Unit
run stop = do
  ref <- Ref.new 1501
  boundary <- Ref.read ref
  let suffix = prepend boundary 3000 Nil
  catchException (log <<< message) do
    low <- Ref.read ref
    let input = prepend 1 (low - 1) suffix
    log (show (ordered show 1 (labels stop input)))
  log (show (ordered identity boundary suffix))

main :: Effect Unit
main = do
  run 1
  run 1500
  run 1501
  run 3000
  run 0
