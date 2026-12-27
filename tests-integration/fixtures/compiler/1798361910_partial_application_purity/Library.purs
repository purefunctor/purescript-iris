module Library where

foreign import observe :: Int -> Int
foreign import collect :: Int -> Int -> Int -> Array Int

pair :: Int -> Int -> Array Int
pair x y = [ x, y ]
