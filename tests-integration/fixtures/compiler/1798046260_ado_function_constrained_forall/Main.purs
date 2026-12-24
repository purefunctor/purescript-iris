module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

map :: (Int -> Int -> Int) -> Int -> Offset => (forall a. a -> Int)
map _ _ _ = offset

apply :: (forall a. a -> Int) -> Int -> Int
apply function _ = function "apply"

applied :: Int
applied = ado
  first <- 1
  second <- 2
  in first
