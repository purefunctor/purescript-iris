module Main where

import Iris.StyleX (className, create, props)

styles = create { root: { color: "red" } }

root :: String
root = (props styles.root).className

shadowed :: String -> String
shadowed className = (props styles.root).className
