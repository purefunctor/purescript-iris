module Main where

class Keep a where
  keep :: Int -> a -> a

instance Keep a where
  keep _ value = value

apply :: (forall a. a -> (forall b. b -> b)) -> Int -> Int
apply function value = function true value

keepSecond :: forall a b. Keep b => a -> b -> b
keepSecond _ value = keep 0 value

result :: Int
result = keepSecond `apply` 7
