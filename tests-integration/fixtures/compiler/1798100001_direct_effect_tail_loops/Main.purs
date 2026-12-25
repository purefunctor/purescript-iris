module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Exception (throw)
import Effect.Ref (Ref)
import Effect.Ref as Ref

foreign import mark :: forall value. String -> value -> value

fresh :: Effect (Ref Int)
fresh = Ref.new 0

closures :: Effect (Ref (Array (Unit -> Int)))
closures = Ref.new []

countdown :: Ref Int -> Int -> Effect Int
countdown counter n = case mark ("pure " <> show n) n of
  0 -> Ref.read counter
  k -> do
    Ref.modify_ (_ + k) counter
    countdown counter (k - 1)

capture :: Ref (Array (Unit -> Int)) -> Int -> Effect Unit
capture store n =
  if n <= 0 then pure unit
  else do
    Ref.modify_ (_ <> [ \_ -> n ]) store
    capture store (n - 1)

swap :: Ref Int -> Int -> Int -> Int -> Effect Int
swap counter a b n =
  if n <= 0 then pure (a * 10 + b)
  else do
    Ref.modify_ (_ + 1) counter
    swap counter b a (n - 1)

branches :: Ref Int -> Int -> Effect Int
branches counter n = do
  when (n == 5) (throw "five")
  Ref.modify_ (_ + 1) counter
  case n `mod` 3 of
    0 -> if n == 0 then Ref.read counter else branches counter (n - 1)
    1 -> do
      let next = branches counter (n - 1)
      next
    _ -> branches counter (n - 1)

optional :: Ref Int -> Maybe Int -> Effect Int
optional counter m = case m of
  Nothing -> Ref.read counter
  Just n -> do
    Ref.modify_ (_ + n) counter
    optional counter (if n <= 1 then Nothing else Just (n - 1))

optionalFrom :: Ref Int -> Int -> Effect Int
optionalFrom counter n = optional counter (Just n)
