package
{
   import Game.Manager.Utility.PopAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4019")]
   public dynamic class clear_mc extends PopAnim
   {
      
      public function clear_mc()
      {
         super();
         addFrameScript(99,this.frame100);
      }
      
      internal function frame100() : *
      {
         stop();
      }
   }
}

