module Main where

keep :: forall a b. a -> b -> a
keep a _ = a

letSelf :: Int
letSelf = let inner = inner in inner

whereSelf :: Int -> Int
whereSelf _ = inner
  where
  inner :: Int
  inner = inner

letGroup :: Int -> Int
letGroup x =
  let
    alpha = keep (\y -> y) beta
    beta = \y -> alpha y
  in
    alpha x
