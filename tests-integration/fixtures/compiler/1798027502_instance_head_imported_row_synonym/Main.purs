module Main where

import Library (Exported, Field)

class Plain (r :: Row Type)
class Applied (r :: Row Type)

instance Plain Exported
instance Applied (Field Int)
