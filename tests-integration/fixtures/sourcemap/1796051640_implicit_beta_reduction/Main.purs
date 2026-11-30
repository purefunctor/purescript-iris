module Main where

import Prelude

once :: String
once =
  let
    render :: forall a. Show a => a -> String
    render = show
  in
    render 1

open :: forall a. Show a => a -> String
open value =
  let
    twice :: forall b. Show b => b -> String
    twice other = show other <> show other
  in
    twice [ value ]
