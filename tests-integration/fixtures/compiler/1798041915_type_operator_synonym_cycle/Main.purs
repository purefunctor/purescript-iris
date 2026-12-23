module Main where

infixl 4 type First as ?
infixl 4 type Second as ??

type First a b = a ?? b

type Second a b = b ? a
