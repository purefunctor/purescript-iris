module Main where

import Prelude

data Pair a b = Pair a b

none :: forall a. Array a
none = []

equation :: (forall a. Pair (Array a) Int) -> String
equation (Pair items count) =
  let (empty :: forall a. Array a) = items
  in show (empty <> [ count ]) <> show (empty <> [ "text" ])

named :: (forall a. Pair (Array a) Int) -> String
named whole@(Pair items _) = case items of
  (empty :: forall a. Array a) -> show (empty <> [ count whole ]) <> show (empty <> [ "text" ])
  where
  count (Pair _ value) = value

record :: (forall a. { items :: Array a }) -> String
record { items } = case items of
  (empty :: forall a. Array a) -> show (empty <> [ 1 ]) <> show (empty <> [ "text" ])

lambda :: (forall a. Array a) -> String
lambda = \(items :: Array _) -> case items of
  (empty :: forall a. Array a) -> show (empty <> [ 1 ]) <> show (empty <> [ "text" ])

guard :: String
guard
  | (items :: Array _) <- none = case items of
      (empty :: forall a. Array a) -> show (empty <> [ 1 ]) <> show (empty <> [ "text" ])
  | true = "other"

results :: Array String
results = [ equation (Pair [] 1), named (Pair [] 1), record { items: [] }, lambda [], guard ]
