module Main where

import Prelude

data Pair a b = Pair a b

pair :: forall a. Pair (Array a) Int
pair = Pair [] 1

branch :: String
branch = case pair of
  Pair items count ->
    (let (empty :: forall a. Array a) = items in show (empty <> [ count ])) <> case items of
      [] -> "empty"
      _ -> "full"

equation :: (forall a. Pair (Array a) Int) -> String
equation (Pair items count) =
  (case items of (empty :: forall a. Array a) -> show (empty <> [ count ])) <> case items of
    [] -> "empty"
    _ -> "full"

letName :: String
letName =
  let
    items = []
  in
    (let (empty :: forall a. Array a) = items in show (empty <> [ 1 ])) <> case items of
      [] -> "empty"
      _ -> "full"

results :: Array String
results = [ branch, equation (Pair [] 1), letName ]
