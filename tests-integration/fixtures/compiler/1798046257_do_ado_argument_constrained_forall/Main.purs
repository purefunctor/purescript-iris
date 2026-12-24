module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

constant :: forall a. Offset => a -> Int
constant _ = offset

bind :: (forall a. a -> Int) -> (Int -> Int) -> Int
bind function next = next (function "bind")

map :: (Int -> Int) -> (forall a. a -> Int) -> Int
map next function = next (function "map")

bound :: Int
bound = do
  value <- constant
  value

mapped :: Int
mapped = ado
  value <- constant
  in value
