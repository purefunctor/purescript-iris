module Main where

import Prelude

closed :: String
closed =
  let
    pair :: forall a b. Show a => Show b => a -> b -> String
    pair a b = show a <> show b
  in
    pair 1 [ true ]

open :: forall a. Show a => a -> String
open value =
  let
    pair :: forall b c. Show b => Show c => b -> c -> String
    pair b c = show b <> show c <> show b
  in
    pair [ value ] true
