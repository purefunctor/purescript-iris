module Main where

choose :: forall a b. Int -> a -> b -> a
choose _ value _ = value

result :: String
result =
  let (first :: forall a b. a -> b -> a) = choose 1
  in first "ok" 1

constant :: forall a b. a -> b -> a
constant value _ = value

polymorphicValue :: Int
polymorphicValue = case constant of
  (first :: forall a b. a -> b -> a) -> first 1 "ignored"
