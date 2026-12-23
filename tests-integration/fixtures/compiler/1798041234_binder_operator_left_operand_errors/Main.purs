module Main where

data Box a = Box a

data Count = Count Int

infixl 5 Box as :+:
infixl 5 Count as :-:

solvedLeft (1 :+: right) = right

invalidLeft ("left" :-: right) = right
