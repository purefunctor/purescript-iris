module Main where

data Tree = Leaf | Node Tree Tree

class Render a where
  render :: a -> Int

class Other a where
  other :: a -> Int

instance Other Int where
  other _ = 1

debug :: Boolean
debug = false

trace :: (Tree -> Int) -> Tree -> Int
trace f = f

instance Render Tree where
  render :: Other Int => Tree -> Int
  render = if debug then trace render else \_ -> 1

result :: Int
result = render Leaf
