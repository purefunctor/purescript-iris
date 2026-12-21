module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)
import Effect.Ref as Ref

data List a = Nil | Cons a (List a)

forEach :: forall a. List a -> (a -> Effect Unit) -> Effect Unit
forEach Nil _ = pure unit
forEach (Cons head tail) callback = do
  callback head
  forEach tail callback

main :: Effect Unit
main = do
  total <- Ref.new 0
  let list = Cons 1 (Cons 2 (Cons 3 (Cons 4 Nil)))
  forEach list \item -> Ref.modify_ (_ + item) total
  latest <- Ref.new "start"
  forEach (Cons "x" (Cons "y" Nil)) \item -> Ref.write item latest
  sum <- Ref.read total
  last <- Ref.read latest
  log (show sum <> " " <> last)
