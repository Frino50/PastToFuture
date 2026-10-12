package
{
   import Game.System.GameObject.Character.Hobbit;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol520")]
   public dynamic class hobbit_mc extends Hobbit
   {
      
      public function hobbit_mc()
      {
         super();
         addFrameScript(39,this.frame40,65,this.frame66,99,this.frame100,120,this.frame121,130,this.frame131,141,this.frame142,162,this.frame163,187,this.frame188);
      }
      
      internal function frame40() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame66() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame100() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame121() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame131() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame142() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame163() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame188() : *
      {
         stop();
      }
   }
}

