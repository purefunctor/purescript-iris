module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..))

none :: forall a. Array a
none = []

constructor :: String
constructor = case Nothing of
  whole@(Just value) -> show (value + 1) <> show whole
  _ -> "none"

annotation :: String
annotation = case none of
  items@(numbers :: Array Int) -> show items <> show numbers

equation :: (forall a. Tuple (Array a) Int) -> String
equation pair@(Tuple items _) = show (items <> [ 1 ]) <> show pair

lambda :: (forall a. Tuple (Array a) Int) -> String
lambda = \pair@(Tuple items _) -> show (items <> [ 1 ]) <> show pair

binding :: String
binding =
  let items@(numbers :: Array Int) = none
  in show items <> show numbers

pairN :: forall a. Tuple (Array a) Int
pairN = Tuple [] 2

nestedGuard :: String
nestedGuard
  | a@b@(Tuple _ n) <- pairN = show (a :: Tuple (Array Int) Int) <> show (b :: Tuple (Array String) Int)

results :: Array String
results =
  [ constructor
  , annotation
  , equation (Tuple [] 2)
  , lambda (Tuple [] 2)
  , binding
  , nestedGuard
  ]
