module Main where

import Prelude

import Control.Monad.ST as ST
import Control.Monad.ST.Ref as Ref
import Effect (Effect)

andThen :: forall f a b. Apply f => f a -> f b -> f b
andThen first second = first *> second

ignore :: forall f a. Functor f => f a -> f Unit
ignore = void

paired :: (Int -> Effect Int) -> Effect Int
paired make =
  let first = make 1
      second = make 2
  in andThen first second

ignored :: (Int -> Effect Int) -> Effect Unit
ignored make = ignore (make 3)

sequenced :: (Int -> Effect Int) -> Effect Unit
sequenced make = do
  ignore (make 4)
  ignore (make 5)

accumulate :: Int -> Int
accumulate n = ST.run do
  ref <- Ref.new 0
  ST.for 0 n \i -> ignore (Ref.modify (_ + i) ref)
  Ref.read ref

twice :: Int -> Int
twice n = ST.run do
  ref <- Ref.new n
  let step = Ref.modify (_ + 1) ref
      read = Ref.read ref
  andThen step (andThen step read)
