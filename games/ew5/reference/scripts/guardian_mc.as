package
{
   import Game.System.GameObject.Character.Guardian;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2558")]
   public dynamic class guardian_mc extends Guardian
   {
      
      public function guardian_mc()
      {
         super();
         addFrameScript(42,this.frame43,222,this.frame223,396,this.frame397,459,this.frame460);
      }
      
      internal function frame43() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame223() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame397() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame460() : *
      {
         stop();
      }
   }
}

