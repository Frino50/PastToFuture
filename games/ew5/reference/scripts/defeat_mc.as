package
{
   import Game.Manager.Utility.PopAnim;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3988")]
   public dynamic class defeat_mc extends PopAnim
   {
      
      public function defeat_mc()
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

