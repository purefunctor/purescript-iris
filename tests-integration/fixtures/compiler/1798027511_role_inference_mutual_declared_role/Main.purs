module Main where

data User a = User (Declared a)

data Declared a = Declared (User a)

type role Declared nominal
