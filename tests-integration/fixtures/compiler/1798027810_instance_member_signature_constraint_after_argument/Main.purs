module Main where

class Value a where
  value :: a

instance Value Int where
  value = 42

class Other a where
  other :: a

instance Other Int where
  other = 1

class Handler a where
  handle :: Value Int => a -> Other Int => Boolean -> Int

instance Handler Int where
  handle :: Other Int => Value Int => Int -> Other Int => Boolean -> Int
  handle _ flag = if flag then value else other

handled :: Array Int
handled = [ handle 7 true, handle 7 false ]
