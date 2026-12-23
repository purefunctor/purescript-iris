module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Exception (catchException, message)
import Effect.Ref as Ref
import Partial.Unsafe (unsafeCrashWith)

data List a = Nil | Cons a (List a)

label :: Int -> Int -> String
label index value = show index <> ":" <> show value

indexed :: Int -> List Int -> List String
indexed _ Nil = Nil
indexed index (Cons head tail) = Cons (label index head) (indexed (index + 1) tail)

checked :: Int -> List Int -> List Int
checked _ Nil = Nil
checked limit (Cons head tail)
  | head == limit = unsafeCrashWith ("rejected " <> show head)
  | otherwise = Cons (head + 1) tail

checkedMap :: Int -> List Int -> List String
checkedMap limit list = case checked limit list of
  Nil -> Nil
  Cons head tail -> Cons (label 0 head) (checkedMap limit tail)

render :: List String -> String
render Nil = "end"
render (Cons head tail) = head <> " " <> render tail

main :: Effect Unit
main = do
  ref <- Ref.new 3
  start <- Ref.read ref
  let list = Cons start (Cons 7 (Cons 5 Nil))
  log (render (indexed 10 list))
  catchException (log <<< message) do
    limit <- Ref.read ref
    log (render (checkedMap (limit + 2) list))
