module Main where

import Data.Function.Uncurried (Fn2)
import Library (call, forward, observe)

type Operation = Fn2 Int Int Int

indirect :: Int -> Int
indirect x = call x

direct :: Operation -> Int -> Int -> Int
direct f x y = forward f (observe x) (observe y)

member :: { op :: Operation } -> Int -> Int -> Int
member r x y = forward r.op (observe x) (observe y)

partial :: Operation -> Int -> Int -> Int
partial f x = forward f (observe x)
