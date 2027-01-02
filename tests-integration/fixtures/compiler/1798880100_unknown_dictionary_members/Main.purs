module Main where

import Prelude

showBoth :: forall a. Show a => a -> a -> String
showBoth x y = show x <> show y

same :: forall a. Eq a => a -> a -> Boolean
same = eq

highest :: forall a. Bounded a => a
highest = top

ordered :: forall a. Ord a => a -> a -> Ordering
ordered x y = compare x y

smaller :: forall a. Ord a => a -> a -> Boolean
smaller x y = x < y

combine :: forall a. Monoid a => a -> a
combine x = x <> mempty
