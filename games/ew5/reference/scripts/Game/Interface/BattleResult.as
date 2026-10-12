package Game.Interface
{
   import Game.System.StatDef.*;
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   import flash.net.*;
   import flash.text.TextField;
   
   public class BattleResult extends MovieClip
   {
      
      public var btn_close:SimpleButton;
      
      public var exp2:TextField;
      
      public var btn_playmore:SimpleButton;
      
      public var ads:MovieClip;
      
      public var link_ew4:SimpleButton;
      
      public var item:TextField;
      
      public var link_ew2:SimpleButton;
      
      public var link_ew3:SimpleButton;
      
      public var link_ew1:SimpleButton;
      
      public var item2:TextField;
      
      public var exp:TextField;
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var dispCont:*;
      
      public function BattleResult()
      {
         super();
      }
      
      public function init(param1:*, param2:*) : *
      {
         var expReward:int;
         var expBonus:int;
         var itemReward:int;
         var unitReward:int;
         var stUnit:*;
         var stItem:*;
         var clipEnding:* = undefined;
         var MGFRAMEWORK:* = param1;
         var BSYSTEM:* = param2;
         this.mGF = MGFRAMEWORK;
         this.bSys = BSYSTEM;
         this.dispCont = this.mGF.contMENU2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_close.addEventListener(MouseEvent.CLICK,this.closeClick,false,0,true);
         this.btn_playmore.addEventListener(MouseEvent.CLICK,this.playmoreClick,false,0,true);
         this.link_ew1.addEventListener(MouseEvent.CLICK,this.linkEW1Click,false,0,true);
         this.link_ew2.addEventListener(MouseEvent.CLICK,this.linkEW2Click,false,0,true);
         this.link_ew3.addEventListener(MouseEvent.CLICK,this.linkEW3Click,false,0,true);
         this.link_ew4.addEventListener(MouseEvent.CLICK,this.linkEW4Click,false,0,true);
         this.exp.htmlText = String(0);
         this.exp2.htmlText = String(0);
         this.item.htmlText = String("");
         this.item2.htmlText = String("");
         expReward = int(this.bSys.battle_exp_reward);
         expBonus = this.bSys.battle_enemy_kill * 0.3;
         itemReward = 0;
         unitReward = 0;
         stUnit = new CharBaseStat();
         stItem = new CharItemStat();
         stUnit.initNameID(this.bSys.battle_unit_reward);
         stItem.initNameID(this.bSys.battle_item_reward);
         unitReward = int(stUnit.id);
         itemReward = int(stItem.id);
         if(this.bSys.battle_result == "win")
         {
            this.exp.htmlText = String(expReward);
            this.exp2.htmlText = String(expBonus);
            if(unitReward > 0)
            {
               if(this.mGF.datMgr.unitGetValue(unitReward,"stat") == 0)
               {
                  if(stUnit.name_str != "")
                  {
                     this.item.htmlText = String("Unlock " + stUnit.name_str);
                  }
               }
            }
            if(itemReward > 0)
            {
               this.item2.htmlText = String(stItem.name_str);
            }
            this.mGF.soundMgr.playBgmWin();
         }
         else
         {
            expReward = 0;
            expBonus *= 0.5;
            itemReward = 0;
            unitReward = 0;
            this.exp2.htmlText = String(expBonus);
            this.mGF.soundMgr.playBgmLose();
         }
         this.mGF.datMgr.unitSetValue(this.mGF.datMgr.hero_select_id,"exp",this.mGF.datMgr.unitGetValue(this.mGF.datMgr.hero_select_id,"exp") + expReward + expBonus);
         this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip1_id,"exp",this.mGF.datMgr.unitGetValue(this.mGF.datMgr.unit_equip1_id,"exp") + expReward + expBonus);
         this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip2_id,"exp",this.mGF.datMgr.unitGetValue(this.mGF.datMgr.unit_equip2_id,"exp") + expReward + expBonus);
         this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip3_id,"exp",this.mGF.datMgr.unitGetValue(this.mGF.datMgr.unit_equip3_id,"exp") + expReward + expBonus);
         this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip4_id,"exp",this.mGF.datMgr.unitGetValue(this.mGF.datMgr.unit_equip4_id,"exp") + expReward + expBonus);
         this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip5_id,"exp",this.mGF.datMgr.unitGetValue(this.mGF.datMgr.unit_equip5_id,"exp") + expReward + expBonus);
         this.mGF.datMgr.unitSetValue(this.mGF.datMgr.unit_equip6_id,"exp",this.mGF.datMgr.unitGetValue(this.mGF.datMgr.unit_equip6_id,"exp") + expReward + expBonus);
         if(unitReward > 0)
         {
            if(this.mGF.datMgr.unitGetValue(unitReward,"stat") == 0)
            {
               this.mGF.datMgr.unitSetValue(unitReward,"stat",1);
            }
         }
         if(itemReward > 0)
         {
            if(this.mGF.datMgr.itemGetValue(itemReward) <= 0)
            {
               this.mGF.datMgr.itemSetValue(itemReward,1);
            }
            this.mGF.datMgr.itemSetValue(itemReward,this.mGF.datMgr.itemGetValue(itemReward) + 1);
         }
         if(this.bSys.battle_result == "win")
         {
            if(this.bSys.battle_stage == 12)
            {
               if(this.mGF.datMgr.stageGetValue("normal",12) == 0)
               {
                  if(this.mGF.datMgr.hero_select_id == 1)
                  {
                     this.mGF.soundMgr.playBgmHeroTheme1();
                     clipEnding = new ending_hero1_mc();
                  }
                  else if(this.mGF.datMgr.hero_select_id == 2)
                  {
                     this.mGF.soundMgr.playBgmHeroTheme2();
                     clipEnding = new ending_hero2_mc();
                  }
                  else
                  {
                     this.mGF.soundMgr.playBgmHeroTheme3();
                     clipEnding = new ending_hero3_mc();
                  }
                  clipEnding.init(this.mGF);
               }
            }
            if(this.bSys.battle_stage == 1)
            {
               this.mGF.datMgr.stageSetValue("normal",1,this.mGF.datMgr.stageGetValue("normal",1) + 1);
            }
            if(this.bSys.battle_stage == 2)
            {
               this.mGF.datMgr.stageSetValue("normal",2,this.mGF.datMgr.stageGetValue("normal",2) + 1);
            }
            if(this.bSys.battle_stage == 3)
            {
               this.mGF.datMgr.stageSetValue("normal",3,this.mGF.datMgr.stageGetValue("normal",3) + 1);
            }
            if(this.bSys.battle_stage == 4)
            {
               this.mGF.datMgr.stageSetValue("normal",4,this.mGF.datMgr.stageGetValue("normal",4) + 1);
            }
            if(this.bSys.battle_stage == 5)
            {
               this.mGF.datMgr.stageSetValue("normal",5,this.mGF.datMgr.stageGetValue("normal",5) + 1);
            }
            if(this.bSys.battle_stage == 6)
            {
               this.mGF.datMgr.stageSetValue("normal",6,this.mGF.datMgr.stageGetValue("normal",6) + 1);
            }
            if(this.bSys.battle_stage == 7)
            {
               this.mGF.datMgr.stageSetValue("normal",7,this.mGF.datMgr.stageGetValue("normal",7) + 1);
            }
            if(this.bSys.battle_stage == 8)
            {
               this.mGF.datMgr.stageSetValue("normal",8,this.mGF.datMgr.stageGetValue("normal",8) + 1);
            }
            if(this.bSys.battle_stage == 9)
            {
               this.mGF.datMgr.stageSetValue("normal",9,this.mGF.datMgr.stageGetValue("normal",9) + 1);
            }
            if(this.bSys.battle_stage == 10)
            {
               this.mGF.datMgr.stageSetValue("normal",10,this.mGF.datMgr.stageGetValue("normal",10) + 1);
            }
            if(this.bSys.battle_stage == 11)
            {
               this.mGF.datMgr.stageSetValue("normal",11,this.mGF.datMgr.stageGetValue("normal",11) + 1);
            }
            if(this.bSys.battle_stage == 12)
            {
               this.mGF.datMgr.stageSetValue("normal",12,this.mGF.datMgr.stageGetValue("normal",12) + 1);
            }
            if(this.bSys.battle_stage == 13)
            {
               this.mGF.datMgr.stageSetValue("extra",1,this.mGF.datMgr.stageGetValue("extra",1) + 1);
            }
            if(this.bSys.battle_stage == 14)
            {
               this.mGF.datMgr.stageSetValue("extra",2,this.mGF.datMgr.stageGetValue("extra",2) + 1);
            }
            if(this.bSys.battle_stage == 15)
            {
               this.mGF.datMgr.stageSetValue("extra",3,this.mGF.datMgr.stageGetValue("extra",3) + 1);
            }
            if(this.bSys.battle_stage == 16)
            {
               this.mGF.datMgr.stageSetValue("extra",4,this.mGF.datMgr.stageGetValue("extra",4) + 1);
            }
            if(this.bSys.battle_stage == 17)
            {
               this.mGF.datMgr.stageSetValue("extra",5,this.mGF.datMgr.stageGetValue("extra",5) + 1);
            }
            if(this.bSys.battle_stage == 18)
            {
               this.mGF.datMgr.stageSetValue("extra",6,this.mGF.datMgr.stageGetValue("extra",6) + 1);
            }
            if(this.bSys.battle_stage == 19)
            {
               this.mGF.datMgr.stageSetValue("extra",7,this.mGF.datMgr.stageGetValue("extra",7) + 1);
            }
            if(this.bSys.battle_stage == 20)
            {
               this.mGF.datMgr.stageSetValue("extra",8,this.mGF.datMgr.stageGetValue("extra",8) + 1);
            }
            if(this.bSys.battle_stage == 21)
            {
               this.mGF.datMgr.stageSetValue("trial",1,this.mGF.datMgr.stageGetValue("trial",1) + 1);
            }
            if(this.bSys.battle_stage == 22)
            {
               this.mGF.datMgr.stageSetValue("trial",2,this.mGF.datMgr.stageGetValue("trial",2) + 1);
            }
            if(this.bSys.battle_stage == 23)
            {
               this.mGF.datMgr.stageSetValue("trial",3,this.mGF.datMgr.stageGetValue("trial",3) + 1);
            }
            if(this.bSys.battle_stage == 24)
            {
               this.mGF.datMgr.stageSetValue("trial",4,this.mGF.datMgr.stageGetValue("trial",4) + 1);
            }
            if(this.bSys.battle_stage == 25)
            {
               this.mGF.datMgr.stageSetValue("trial",5,this.mGF.datMgr.stageGetValue("trial",5) + 1);
            }
            this.mGF.datMgr.stat_total_battle += 1;
         }
         this.mGF.datMgr.total_kill += this.bSys.battle_enemy_kill;
         this.mGF.isPaused = true;
         this.ads.buttonMode = true;
         this.ads.addEventListener(MouseEvent.CLICK,function(param1:MouseEvent):void
         {
            var _loc2_:URLRequest = new URLRequest("http://bit.ly/12C9CS1");
            navigateToURL(_loc2_,"_blank");
         },false,0,true);
         trace("init battle result ... ok !");
      }
      
      public function destroy() : *
      {
         this.mGF.soundMgr.playBgmWorld();
         this.btn_playmore.removeEventListener(MouseEvent.CLICK,this.playmoreClick);
         this.btn_close.removeEventListener(MouseEvent.CLICK,this.closeClick);
         this.link_ew1.removeEventListener(MouseEvent.CLICK,this.linkEW1Click);
         this.link_ew2.removeEventListener(MouseEvent.CLICK,this.linkEW2Click);
         this.link_ew3.removeEventListener(MouseEvent.CLICK,this.linkEW3Click);
         this.link_ew4.removeEventListener(MouseEvent.CLICK,this.linkEW4Click);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.bSys = null;
         this.mGF = null;
         trace("destroy battle menu... ok !");
      }
      
      private function playmoreClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function closeClick(param1:MouseEvent) : void
      {
         this.bSys.x_fog = -1000;
         this.bSys.quit = true;
         this.mGF.isPaused = false;
         this.destroy();
      }
      
      private function linkEW1Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkEW2Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war-2/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkEW3Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war-3/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkEW4Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war-4/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
   }
}

