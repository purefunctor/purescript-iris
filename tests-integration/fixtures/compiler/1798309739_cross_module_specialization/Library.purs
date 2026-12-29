module Library (Tree(..), capture, keep, member, twice) where

import Prelude (class Ord, Ordering(..), compare)

foreign import observe :: Int -> Int

capture :: Int -> Int -> Int
capture n = keep (observe n)

keep :: forall a b. a -> b -> a
keep a _ = a

twice :: forall a. a -> Array a
twice a = [ a, a ]

data Tree a = Leaf | Node a (Tree a) (Tree a)

member :: forall a. Ord a => a -> Tree a -> Boolean
member key = go
  where
  go Leaf = false
  go (Node value left right) = case compare key value of
    GT -> go right
    LT -> go left
    EQ -> true
