module Main where

import Prelude

import Effect (Effect)
import Effect.Console (log)

data List a = Nil | Cons a (List a)

foldrList :: forall a b. (a -> b -> b) -> b -> List a -> b
foldrList function initial = case _ of
  Nil -> initial
  Cons head tail -> function head (foldrList function initial tail)

forList_ :: forall m a. Applicative m => List a -> (a -> m Unit) -> m Unit
forList_ list function = foldrList ((*>) <<< function) (pure unit) list

main :: Effect Unit
main = forList_ (Cons 1 (Cons 2 (Cons 3 Nil))) \value -> log ("item " <> show value)
