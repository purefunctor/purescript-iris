module Main where

data Pair a b = Pair a b

infixr 5 Pair as :|

constructor :: Pair (Int -> Int) Int -> String
constructor (Pair (function :: forall a. a -> a) _) = function "text"

operator :: Pair (Int -> Int) Int -> String
operator ((function :: forall a. a -> a) :| _) = function "text"

record :: { field :: Int -> Int } -> String
record { field: (function :: forall a. a -> a) } = function "text"

array :: Array (Int -> Int) -> String
array [ (function :: forall a. a -> a) ] = function "text"
array _ = "empty"
