module Main where

data First :: Result -> Type
data First a = First (forall (x :: First Int). Second x)

type Function = Argument -> Result

type Result = Type

data Second :: Function
data Second a = Second

type Argument = First Int
