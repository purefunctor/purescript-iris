module Main where

type Rec a b = Rec b a

infixl 6 type Rec as ??

type Operator = Int ?? Int
