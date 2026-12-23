module Main where

type Three a b c = a
infixl 6 type Three as +++

type Four a b c d = b
infixl 6 type Four as ++++

type Bad = Int +++ Int

type T = Int ++++ Boolean
