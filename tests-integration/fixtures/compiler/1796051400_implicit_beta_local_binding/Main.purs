module Main where

import Prelude

once :: String
once =
  let
    render :: forall a. Show a => a -> String
    render = show
  in
    render 1

twice :: String
twice =
  let
    render :: forall a. Show a => a -> String
    render = show
  in
    render 1 <> render true

explicit :: Int
explicit = (\value -> value + 1) 2
