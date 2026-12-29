module Library (forward, observe, call) where

import Data.Function.Uncurried (Fn2)

foreign import forward :: Fn2 Int Int Int -> Int -> Int -> Int
foreign import observe :: Int -> Int
foreign import implementation :: Int -> Int

call :: Int -> Int
call x = implementation x
