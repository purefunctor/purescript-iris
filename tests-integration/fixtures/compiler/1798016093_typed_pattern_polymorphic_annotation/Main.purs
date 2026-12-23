module Main where

successor :: Int -> Int
successor _ = 0

equation :: (Int -> Int) -> String
equation (function :: forall a. a -> a) = function "text"

lambda :: (Int -> Int) -> String
lambda = \(function :: forall a. a -> a) -> function "text"

inferredLambda :: String
inferredLambda = (\(function :: forall a. a -> a) -> function "text") successor

letPattern :: String
letPattern =
  let (function :: forall a. a -> a) = successor
  in function "text"

casePattern :: String
casePattern = case successor of
  (function :: forall a. a -> a) -> function "text"

guardPattern :: String
guardPattern
  | (function :: forall a. a -> a) <- successor = function "text"
