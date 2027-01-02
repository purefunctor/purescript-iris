module Main where

import Data.Function.Uncurried (Fn4, runFn4)

foreign import select :: Fn4 Boolean (Int -> Boolean) String Int (Int -> Boolean)

partial :: String -> Int -> Int -> Boolean
partial = runFn4 select false (\_ -> true)
