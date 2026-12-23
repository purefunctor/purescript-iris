module Main where

import Prelude

import Data.Maybe (Maybe(..))

data Pair a b = Pair a b

empty :: forall a. Pair (Maybe a) (Array a)
empty = Pair Nothing []

equation :: (forall a. Maybe a) -> Int -> String
equation (_ :: forall a. Maybe a) 0 = "zero"
equation (value :: Maybe _) _ = case value of
  Nothing -> "nothing"
  Just _ -> "just"

equations :: Array String
equations = [equation Nothing 0, equation Nothing 1]

branch :: Int -> String
branch count = case [], count of
  (_ :: forall a. Array a), 0 -> "zero"
  values, _ -> case values of
    [] -> "empty"
    _ -> "values"

equationSibling :: (forall a. Pair (Maybe a) (Array a)) -> String
equationSibling (Pair (value :: forall a. Maybe a) values) = case values of
  [] -> show (value :: Maybe Int)
  _ -> "values"

lambdaSibling :: (forall a. Pair (Maybe a) (Array a)) -> String
lambdaSibling = \(Pair (value :: forall a. Maybe a) values) -> case values of
  [] -> show (value :: Maybe Int)
  _ -> "values"

branchSibling :: String
branchSibling = case empty of
  Pair (value :: forall a. Maybe a) values -> case values of
    [] -> show (value :: Maybe Int)
    _ -> "values"

letSibling :: String
letSibling =
  let (Pair (value :: forall a. Maybe a) values) = empty
  in case values of
    [] -> show (value :: Maybe Int)
    _ -> "values"

whereSibling :: String
whereSibling = case values of
  [] -> show (value :: Maybe Int)
  _ -> "values"
  where
  (Pair (value :: forall a. Maybe a) values) = empty

siblings :: Array String
siblings =
  [ equationSibling empty
  , lambdaSibling empty
  , branchSibling
  , letSibling
  , whereSibling
  ]
