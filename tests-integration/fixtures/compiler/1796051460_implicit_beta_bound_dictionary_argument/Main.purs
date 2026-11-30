module Main where

import Prelude

open :: forall a. Show a => a -> String
open value =
  let
    twice :: forall b. Show b => b -> String
    twice other = show other <> show other
  in
    twice [ value ]

superclass :: forall a. Ord a => a -> a -> Boolean
superclass left right =
  let
    same :: forall b. Eq b => b -> b -> Boolean
    same x y = x == y
  in
    same left right
