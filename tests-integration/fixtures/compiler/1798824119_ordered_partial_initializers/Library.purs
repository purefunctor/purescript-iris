module Library where

foreign import curried :: Int -> (Int -> Int -> Int) -> Int -> Int
foreign import observe :: Int -> Int
foreign import pick :: Array Int -> (Int -> Int) -> Int -> Int
foreign import eager :: Int -> Int -> Int
