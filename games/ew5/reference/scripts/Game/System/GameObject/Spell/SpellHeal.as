package Game.System.GameObject.Spell
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class SpellHeal extends MovieClip
   {
      
      public var boxHit:MovieClip;
      
      private var mGF:* = null;
      
      private var bSys:* = null;
      
      private var dispCont:* = null;
      
      private var _is_paused:Boolean = false;
      
      private var power:int = 100;
      
      public function SpellHeal()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("heal destroy !!=");
      }
      
      public function init(param1:*, param2:int = 0, param3:int = 0, param4:Number = 1, param5:int = 0) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contEFFECT;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = param2;
         this.y = param3;
         this.scaleX = this.scaleY = param4;
         this.gotoAndPlay(1);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.mGF.soundMgr.playSoundEffect("se_heal2",1);
      }
      
      public function setPower(param1:int = 100) : *
      {
         this.power = param1;
      }
      
      public function isPaused() : Boolean
      {
         if(this.mGF.isPaused)
         {
            if(this._is_paused == false)
            {
               this._is_paused = true;
               this.stop();
            }
         }
         else if(this._is_paused)
         {
            this._is_paused = false;
            this.play();
         }
         return this._is_paused;
      }
      
      private function update() : *
      {
         var _loc1_:int = 0;
         var _loc2_:int = 0;
         var _loc3_:* = undefined;
         var _loc4_:* = undefined;
         if(this.currentFrame == 34)
         {
            _loc1_ = 0;
            _loc2_ = int(this.mGF.contUNIT.numChildren);
            _loc4_ = 0;
            while(_loc4_ < _loc2_)
            {
               _loc3_ = this.mGF.contUNIT.getChildAt(_loc4_);
               if(_loc3_.isKOED() == false && _loc3_.getAlignment() == "ally")
               {
                  if(this.boxHit.hitTestObject(_loc3_.boxBody))
                  {
                     _loc3_.setDamageHeal(this.power);
                     _loc1_++;
                  }
               }
               _loc4_++;
            }
         }
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(this.isPaused() == false)
         {
            this.update();
         }
         if(this.currentFrame >= this.totalFrames)
         {
            this.destroy();
         }
      }
   }
}

