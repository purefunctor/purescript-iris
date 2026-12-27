module Library where

import Data.Function.Uncurried (Fn2)

foreign import forward :: Fn2 Int Int Int -> Int -> Int -> Int
foreign import observe :: Int -> Int
