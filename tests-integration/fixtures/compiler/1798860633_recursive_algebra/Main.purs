-- @inline Main.fold arity=2
-- @inline Main.functorTreeF.map arity=2
module Main where

import Prelude

newtype Fix f = Fix (f (Fix f))

data TreeF a = Leaf Int | Fork a a

derive instance functorTreeF :: Functor TreeF

fold :: forall f a. Functor f => (f a -> a) -> Fix f -> a
fold reduce = go
  where
  go (Fix layer) = reduce (map go layer)

difference :: TreeF Int -> Int
difference (Leaf n) = n
difference (Fork left right) = left - right

evaluate :: Fix TreeF -> Int
evaluate = fold difference
