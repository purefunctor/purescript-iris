module Main where

import Prelude

import Data.Maybe (Maybe(..))

data Pair a b = Pair a b

infixr 5 Pair as :|

constructor :: (forall a. Pair (Array a) Int) -> String
constructor (Pair (items :: forall a. Array a) count) =
  show (items <> [count]) <> show (items <> ["text"])

operator :: (forall a. Pair (Array a) Int) -> String
operator ((items :: forall a. Array a) :| count) =
  show (items <> [count]) <> show (items <> ["text"])

record :: (forall a. { items :: Array a, count :: Int }) -> String
record { items: (items :: forall a. Array a), count } =
  show (items <> [count]) <> show (items <> ["text"])

array :: (forall a. Array (Pair (Maybe a) Int)) -> Int
array [Pair Nothing _, Pair (_ :: forall a. Maybe a) count] = count
array _ = 0

lambda :: (forall a. { items :: Array a, count :: Int }) -> String
lambda = \{ items: (items :: forall a. Array a), count } ->
  show (items <> [count]) <> show (items <> ["text"])

laterEquation :: (forall a. Pair (Maybe a) Int) -> Int -> Int
laterEquation (Pair _ count) 0 = count
laterEquation (Pair (_ :: forall a. Maybe a) _) value = value

class Describe subject where
  describe :: subject -> (forall a. Pair (Array a) Int) -> String

instance Describe Unit where
  describe _ (Pair (items :: forall a. Array a) count) =
    show (items <> [count]) <> show (items <> ["text"])

results :: Array String
results =
  [ constructor (Pair [] 5)
  , operator (Pair [] 5)
  , record { items: [], count: 5 }
  , lambda { items: [], count: 5 }
  , describe unit (Pair [] 5)
  ]

counts :: Array Int
counts =
  [ array [Pair Nothing 4, Pair Nothing 5]
  , laterEquation (Pair Nothing 5) 0
  , laterEquation (Pair Nothing 5) 1
  ]
