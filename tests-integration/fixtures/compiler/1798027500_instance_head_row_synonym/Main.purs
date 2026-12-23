module Main where

type Labelled = (x :: Int)
type Alias = Labelled
type Field a = (x :: a)
type Open r = (x :: Int | r)

class Plain (r :: Row Type)
class Nested (r :: Row Type)
class Applied (r :: Row Type)
class Extended (r :: Row Type)
class Tail (r :: Row Type)

instance Plain Labelled
instance Nested Alias
instance Applied (Field Int)
instance Extended (Open r)
instance Tail ( | Labelled )
