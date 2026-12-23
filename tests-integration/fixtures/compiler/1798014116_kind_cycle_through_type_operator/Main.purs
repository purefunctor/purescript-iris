module Main where

type A :: B
type A = Int

type S a b = A

infixr 5 type S as ~>

type B = Int ~> Int

x :: A -> Int
x a = a
